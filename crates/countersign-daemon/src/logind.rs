//! Locks the vault when logind reports a screen lock or an imminent sleep.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use countersign_ipc::VaultState;
use futures_util::{Stream, StreamExt};
use tokio::time::{sleep, timeout};
use zbus::wire::{OwnedFd, OwnedObjectPath};
use zbus::{Connection, proxy};

use crate::core::{Daemon, LockReason};

#[proxy(
    interface = "org.freedesktop.login1.Manager",
    default_service = "org.freedesktop.login1",
    default_path = "/org/freedesktop/login1"
)]
trait Manager {
    fn inhibit(&self, what: &str, who: &str, why: &str, mode: &str) -> zbus::Result<OwnedFd>;
    fn get_user(&self, uid: u32) -> zbus::Result<OwnedObjectPath>;
    #[zbus(signal)]
    fn prepare_for_sleep(&self, start: bool) -> zbus::Result<()>;
}

#[proxy(interface = "org.freedesktop.login1.User", default_service = "org.freedesktop.login1")]
trait User {
    #[zbus(property)]
    fn display(&self) -> zbus::Result<(String, OwnedObjectPath)>;
}

#[proxy(interface = "org.freedesktop.login1.Session", default_service = "org.freedesktop.login1")]
trait Session {
    #[zbus(signal)]
    fn lock(&self) -> zbus::Result<()>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Watch {
    Sleep,
    Session,
}

const RETRY: Duration = if cfg!(test) { Duration::from_millis(10) } else { Duration::from_secs(1) };
const MAX_RETRY: Duration = Duration::from_secs(60);
const CALL_TIMEOUT: Duration = Duration::from_secs(10);

pub async fn watch(daemon: Arc<Daemon>, watch: Watch) {
    supervise(&daemon, watch, || subscribe(watch)).await;
}

async fn subscribe(watch: Watch) -> Result<(impl Stream<Item = Result<bool>>, ManagerProxy<'static>)> {
    let conn = Connection::system().await?;
    let manager = ManagerProxy::new(&conn).await?;
    // zbus can follow a replacement service without ending the signal stream.
    // The old inhibitor and display session need replacing in that case too.
    let mut owners = manager.inner().receive_owner_changed().await?;
    let signals = match watch {
        Watch::Sleep => {
            // Merely subscribing succeeds even on a bus with no logind.
            zbus::fdo::DBusProxy::new(&conn)
                .await?
                .get_name_owner(manager.inner().destination().clone())
                .await?;
            manager.receive_prepare_for_sleep().await?.map(|signal| Ok(signal.args()?.start)).left_stream()
        }
        Watch::Session => {
            // SAFETY: getuid has no preconditions.
            let uid = unsafe { libc::getuid() };
            let user = UserProxy::builder(&conn).path(manager.get_user(uid).await?).build().await?;
            let (_, path) = user.display().await?;
            anyhow::ensure!(path.as_str() != "/", "no display session");
            let session = SessionProxy::builder(&conn).path(path).build().await?;
            session.receive_lock().await?.map(|_| Ok(true)).right_stream()
        }
    };
    Ok((signals.take_until(async move { owners.next().await }), manager))
}

trait SleepDelay {
    type Guard;
    async fn acquire(&self) -> Result<Self::Guard>;
}

impl SleepDelay for ManagerProxy<'_> {
    type Guard = OwnedFd;

    async fn acquire(&self) -> Result<OwnedFd> {
        Ok(self.inhibit("sleep", "Countersign", "Lock the vault before the computer sleeps", "delay").await?)
    }
}

async fn supervise<S, D, F>(daemon: &Daemon, watch: Watch, mut connect: impl FnMut() -> F)
where
    F: Future<Output = Result<(S, D)>>,
    S: Stream<Item = Result<bool>>,
    D: SleepDelay,
{
    let mut retry = RETRY;
    let mut degraded = false;
    loop {
        let subscription = timeout(CALL_TIMEOUT, connect()).await.context("subscription timed out").flatten();
        let error = match subscription {
            Ok((signals, delay)) => {
                if degraded {
                    tracing::info!(?watch, "logind lock coverage restored");
                    degraded = false;
                }
                // A stream that immediately closes again is still failing.
                let connected = tokio::time::Instant::now();
                let error = watch_connected(daemon, watch, signals, delay).await;
                if connected.elapsed() >= RETRY {
                    retry = RETRY;
                }
                error
            }
            Err(error) => error,
        };
        if !degraded {
            tracing::warn!(?watch, %error, "logind lock coverage degraded, retrying");
            degraded = true;
        }
        sleep(retry).await;
        retry = (retry * 2).min(MAX_RETRY);
    }
}

async fn watch_connected(
    daemon: &Daemon,
    watch: Watch,
    signals: impl Stream<Item = Result<bool>>,
    delay: impl SleepDelay,
) -> anyhow::Error {
    let mut signals = std::pin::pin!(signals);
    // Keep the inhibitor alive through lock(), even on EOF. Drop it before
    // retrying and request a fresh one on the new connection.
    let mut inhibitor = std::pin::pin!(maintain_inhibitor(daemon, &delay));
    loop {
        let signal = tokio::select! {
            signal = signals.next() => signal.context("signal stream ended").flatten(),
            () = &mut inhibitor, if watch == Watch::Sleep => Err(anyhow::anyhow!("inhibitor watch ended")),
        };
        match signal {
            Ok(true) if watch == Watch::Sleep && daemon.settings().lock_on_suspend => {
                daemon.lock(LockReason::Sleep).await;
                inhibitor.set(maintain_inhibitor(daemon, &delay));
            }
            Ok(true) if watch == Watch::Session && daemon.settings().lock_on_screen_lock => {
                daemon.lock(LockReason::ScreenLocked).await;
            }
            Ok(_) => {}
            Err(error) => {
                if watch == Watch::Sleep && needs_inhibitor(daemon) {
                    daemon.lock(LockReason::Sleep).await;
                }
                return error;
            }
        }
    }
}

fn needs_inhibitor(daemon: &Daemon) -> bool {
    matches!(daemon.status().vault, VaultState::Unlocked | VaultState::Unlocking)
        && daemon.settings().lock_on_suspend
}

/// Retry independently of vault changes and keep processing sleep signals
/// even if logind is slow to answer Inhibit.
async fn maintain_inhibitor(daemon: &Daemon, delay: &impl SleepDelay) {
    let mut status = daemon.subscribe_status();
    let mut settings = daemon.subscribe_settings();
    let mut inhibitor = None;
    let mut request = std::pin::pin!(acquire_inhibitor(delay));
    loop {
        let wanted = needs_inhibitor(daemon);
        if !wanted {
            inhibitor = None;
            request.set(acquire_inhibitor(delay));
        }
        tokio::select! {
            fd = &mut request, if wanted && inhibitor.is_none() => inhibitor = Some(fd),
            changed = status.changed() => if changed.is_err() { return },
            changed = settings.changed() => if changed.is_err() { return },
        }
    }
}

async fn acquire_inhibitor<D: SleepDelay>(delay: &D) -> D::Guard {
    let mut retry = RETRY;
    loop {
        match timeout(CALL_TIMEOUT, delay.acquire()).await.context("inhibitor request timed out").flatten() {
            Ok(fd) => {
                if retry != RETRY {
                    tracing::info!("logind sleep delay restored");
                }
                return fd;
            }
            Err(error) => {
                if retry == RETRY {
                    tracing::warn!(%error, "cannot delay sleep to lock the vault, retrying");
                }
                sleep(retry).await;
                retry = (retry * 2).min(MAX_RETRY);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::tests::daemon;
    use futures_util::stream;
    use tokio::sync::{mpsc, oneshot};

    type Signal = Result<bool>;
    type Attempt = oneshot::Sender<Result<mpsc::UnboundedReceiver<Signal>>>;
    type Request = oneshot::Sender<Result<Guard>>;

    // Report the vault state at the instant the delay is released.
    struct Guard(Arc<Daemon>, mpsc::UnboundedSender<VaultState>);

    impl Drop for Guard {
        fn drop(&mut self) {
            let _ = self.1.send(self.0.status().vault);
        }
    }

    impl SleepDelay for mpsc::UnboundedSender<Request> {
        type Guard = Guard;

        async fn acquire(&self) -> Result<Guard> {
            let (request, response) = oneshot::channel();
            self.send(request).unwrap();
            response.await?
        }
    }

    async fn next<T>(rx: &mut mpsc::UnboundedReceiver<T>) -> T {
        timeout(Duration::from_secs(2), rx.recv()).await.unwrap().unwrap()
    }

    fn start(
        daemon: Arc<Daemon>,
        watch: Watch,
    ) -> (mpsc::UnboundedReceiver<Attempt>, mpsc::UnboundedReceiver<Request>) {
        let (attempts, attempts_rx) = mpsc::unbounded_channel::<Attempt>();
        let (requests, requests_rx) = mpsc::unbounded_channel::<Request>();
        tokio::spawn(async move {
            supervise(&daemon, watch, || {
                let (attempt, response) = oneshot::channel();
                attempts.send(attempt).unwrap();
                let delay = requests.clone();
                async move {
                    let mut signals = response.await??;
                    Ok((stream::poll_fn(move |cx| signals.poll_recv(cx)), delay))
                }
            })
            .await;
        });
        (attempts_rx, requests_rx)
    }

    async fn connect(attempts: &mut mpsc::UnboundedReceiver<Attempt>) -> mpsc::UnboundedSender<Signal> {
        let (tx, rx) = mpsc::unbounded_channel();
        next(attempts).await.send(Ok(rx)).unwrap();
        tx
    }

    async fn grant(
        daemon: &Arc<Daemon>,
        requests: &mut mpsc::UnboundedReceiver<Request>,
    ) -> mpsc::UnboundedReceiver<VaultState> {
        let (released, rx) = mpsc::unbounded_channel();
        assert!(next(requests).await.send(Ok(Guard(daemon.clone(), released))).is_ok());
        rx
    }

    #[tokio::test]
    async fn sleep_eof_locks_once_and_reconnects_with_a_fresh_inhibitor() {
        let (daemon, _root) = daemon();
        daemon.update_status(|s| s.vault = VaultState::Unlocking);
        let (mut attempts, mut requests) = start(daemon.clone(), Watch::Sleep);
        let signals = connect(&mut attempts).await;
        let mut released = grant(&daemon, &mut requests).await;
        drop(signals);
        assert_eq!(next(&mut released).await, VaultState::Locked);
        let epoch = daemon.epoch();
        daemon.update_status(|s| s.vault = VaultState::Unlocked);
        next(&mut attempts).await.send(Err(anyhow::anyhow!("offline"))).unwrap();
        let signals = connect(&mut attempts).await;
        let mut released = grant(&daemon, &mut requests).await;
        assert_eq!(daemon.epoch(), epoch);
        signals.send(Ok(true)).unwrap();
        assert_eq!(next(&mut released).await, VaultState::Locked);
    }

    #[tokio::test]
    async fn unavailable_or_disabled_sleep_watch_does_not_lock() {
        let (daemon, _root) = daemon();
        daemon.update_status(|s| s.vault = VaultState::Unlocked);
        let (mut attempts, mut requests) = start(daemon.clone(), Watch::Sleep);
        for _ in 0..2 {
            next(&mut attempts).await.send(Err(anyhow::anyhow!("no logind"))).unwrap();
        }
        let epoch = daemon.epoch();
        assert!(daemon.is_unlocked());
        daemon.set_settings(countersign_ipc::Settings { lock_on_suspend: false, ..daemon.settings() });
        let signals = connect(&mut attempts).await;
        signals.send(Ok(true)).unwrap();
        drop(signals);
        next(&mut attempts).await;
        assert_eq!(daemon.epoch(), epoch);
        assert!(requests.try_recv().is_err());
    }

    #[tokio::test]
    async fn failed_inhibit_retries_without_another_status_change() {
        let (daemon, _root) = daemon();
        daemon.update_status(|s| s.vault = VaultState::Unlocked);
        let (mut attempts, mut requests) = start(daemon.clone(), Watch::Sleep);
        let signals = connect(&mut attempts).await;
        assert!(next(&mut requests).await.send(Err(anyhow::anyhow!("busy"))).is_ok());
        let mut released = grant(&daemon, &mut requests).await;
        signals.send(Err(anyhow::anyhow!("bad signal"))).unwrap();
        assert_eq!(next(&mut released).await, VaultState::Locked);
        next(&mut attempts).await;
    }

    #[tokio::test]
    async fn sleep_does_not_wait_for_a_pending_inhibitor_request() {
        let (daemon, _root) = daemon();
        daemon.update_status(|s| s.vault = VaultState::Unlocked);
        let (mut attempts, mut requests) = start(daemon.clone(), Watch::Sleep);
        let signals = connect(&mut attempts).await;
        let mut released = grant(&daemon, &mut requests).await;
        daemon.set_settings(countersign_ipc::Settings { lock_on_suspend: false, ..daemon.settings() });
        assert_eq!(next(&mut released).await, VaultState::Unlocked);
        daemon.set_settings(countersign_ipc::Settings { lock_on_suspend: true, ..daemon.settings() });
        let _pending = next(&mut requests).await;
        let mut status = daemon.subscribe_status();
        signals.send(Ok(true)).unwrap();
        timeout(Duration::from_secs(2), status.changed()).await.unwrap().unwrap();
        assert_eq!(daemon.status().vault, VaultState::Locked);
    }

    #[tokio::test]
    async fn session_eof_reconnects_and_only_a_lock_signal_locks() {
        let (daemon, _root) = daemon();
        daemon.update_status(|s| s.vault = VaultState::Unlocked);
        let (mut attempts, mut requests) = start(daemon.clone(), Watch::Session);
        drop(connect(&mut attempts).await);
        let signals = connect(&mut attempts).await;
        assert!(daemon.is_unlocked());
        let mut status = daemon.subscribe_status();
        signals.send(Ok(true)).unwrap();
        timeout(Duration::from_secs(2), status.changed()).await.unwrap().unwrap();
        assert_eq!(daemon.status().vault, VaultState::Locked);
        assert!(requests.try_recv().is_err());
    }
}
