//! Settings. Changes apply as you make them; the daemon stores them in
//! `~/.config/countersign/settings.toml`.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use countersign_ipc::{CliState, Request, Response, Settings};
use gtk::{gdk, glib};

use super::gates::{busy_button, confirm_sign_out, server_name, set_button_busy};
use crate::app::App;

const QUICK_BINDING: &str = r#"o.rebind("SUPER + SHIFT + P", "Passwords", "countersign --quick")"#;
const AUTOSTART: &str = r#"o.launch_on_start("countersign --background")"#;

pub fn present(app: &Rc<App>) {
    let parent = super::window::current().map(|w| w.window.clone().upcast::<gtk::Widget>());
    let dialog = build(app, false);
    dialog.present(parent.as_ref());
}

/// Put the offer in view without scrolling past the other settings.
pub(super) fn review_cli_update(app: &Rc<App>, parent: &adw::ApplicationWindow) {
    build(app, true).present(Some(parent));
}

fn spin(title: &str, subtitle: &str, min: f64, max: f64, value: u32) -> adw::SpinRow {
    let row = adw::SpinRow::with_range(min, max, 1.0);
    row.set_title(title);
    row.set_subtitle(subtitle);
    row.set_value(f64::from(value));
    row
}

fn switch(title: &str, subtitle: &str, active: bool) -> adw::SwitchRow {
    adw::SwitchRow::builder().title(title).subtitle(subtitle).active(active).build()
}

/// A row showing text you can copy, such as a Hyprland binding.
fn snippet(title: &str, text: &'static str) -> adw::ActionRow {
    let row = adw::ActionRow::builder().title(title).subtitle(text).subtitle_selectable(true).build();
    row.add_css_class("property");
    let copy = super::icon_button("edit-copy-symbolic", "Copy");
    copy.connect_clicked(move |button| {
        if let Some(display) = gdk::Display::default() {
            display.clipboard().set_text(text);
        }
        button.set_icon_name("object-select-symbolic");
    });
    row.add_suffix(&copy);
    row
}

fn build(app: &Rc<App>, cli_first: bool) -> adw::PreferencesDialog {
    let settings = app.settings.borrow().clone();
    let dialog = adw::PreferencesDialog::builder().title("Settings").search_enabled(false).build();
    let page = adw::PreferencesPage::new();

    let clipboard = adw::PreferencesGroup::builder().title("Clipboard").build();
    let clear = spin(
        "Clear after",
        "Seconds a copied value stays on the clipboard",
        5.0,
        600.0,
        settings.clipboard_clear_secs,
    );
    let follow = switch(
        "Copy the verification code next",
        "After you copy a password, its one-time code replaces it",
        settings.totp_follow_up,
    );
    // The code must follow before the password clears, as the daemon
    // enforces; keep the control within that range.
    let longest = |clear: u32| f64::from(clear.saturating_sub(1).max(1));
    let follow_delay = spin(
        "Code follows after",
        "Seconds",
        1.0,
        longest(settings.clipboard_clear_secs),
        settings.totp_follow_up_secs,
    );
    follow.bind_property("active", &follow_delay, "sensitive").sync_create().build();
    {
        let follow_delay = follow_delay.clone();
        clear.connect_value_notify(move |clear| {
            follow_delay.adjustment().set_upper(longest(clear.value() as u32));
            if follow_delay.value() > follow_delay.adjustment().upper() {
                follow_delay.set_value(follow_delay.adjustment().upper());
            }
        });
    }
    clipboard.add(&clear);
    clipboard.add(&follow);
    clipboard.add(&follow_delay);

    let locking = adw::PreferencesGroup::builder().title("Locking").build();
    let idle = spin(
        "Lock after inactivity",
        "Minutes; 0 never locks for inactivity",
        0.0,
        1440.0,
        settings.lock_after_idle_mins,
    );
    let screen = switch(
        "Lock with the screen",
        "When Hyprland or logind locks the session",
        settings.lock_on_screen_lock,
    );
    let sleep =
        switch("Lock before sleep", "Before the computer suspends or hibernates", settings.lock_on_suspend);
    locking.add(&idle);
    locking.add(&screen);
    locking.add(&sleep);

    let sync = adw::PreferencesGroup::builder().title("Sync").build();
    let interval =
        spin("Sync every", "Minutes; 0 syncs only when unlocking", 0.0, 1440.0, settings.sync_interval_mins);
    sync.add(&interval);

    let desktop = adw::PreferencesGroup::builder()
        .title("Desktop")
        .description(
            "Add these lines to ~/.config/hypr/bindings.lua and autostart.lua. The key replaces Omarchy's \
             Google Photos shortcut.",
        )
        .build();
    let background =
        switch("Keep running when closed", "Quick access opens instantly", settings.close_to_background);
    desktop.add(&background);
    desktop.add(&snippet("Quick access key", QUICK_BINDING));
    desktop.add(&snippet("Start with Hyprland", AUTOSTART));

    let status = app.status.borrow().clone();
    let account = adw::PreferencesGroup::builder().title("Account").build();
    let email =
        status.account.as_ref().and_then(|a| a.email.clone()).unwrap_or_else(|| "Not signed in".into());
    let account_row = adw::ActionRow::builder()
        .title(email)
        .subtitle(server_name(status.account.as_ref().and_then(|a| a.server_url.as_deref())))
        .build();
    let sign_out = gtk::Button::builder()
        .label("Sign out…")
        .valign(gtk::Align::Center)
        .css_classes(["destructive-action"])
        .sensitive(status.account.is_some())
        .build();
    account_row.add_suffix(&sign_out);
    account.add(&account_row);

    let cli = adw::PreferencesGroup::builder().title("Bitwarden CLI").build();
    let (cli_title, cli_subtitle) = match &status.cli {
        CliState::Ready { version, managed: true, .. } => {
            (format!("Official CLI {version}"), "Installed and checked by Countersign".to_owned())
        }
        CliState::Ready { version, managed: false, .. } => (
            format!("Official CLI {version}"),
            settings.cli_path.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "From PATH".into()),
        ),
        CliState::Unsupported { found, minimum } => {
            (format!("Unsupported CLI {found}"), format!("Needs {minimum} or newer"))
        }
        _ => ("Not available".into(), String::new()),
    };
    let cli_row = adw::ActionRow::builder().title(cli_title).subtitle(cli_subtitle).use_markup(false).build();
    cli.add(&cli_row);
    if let Some(next) = super::cli_update::offered(&status.cli) {
        cli.add(&update_row(app, &dialog, next));
    }
    // Keep the installed version and the lock warning together even in a
    // narrow window. A long suffix would squeeze the version into a column.
    let choose = adw::ButtonRow::builder().title("Use a CLI on this computer…").build();
    cli.add(&choose);
    {
        let (app, dialog) = (app.clone(), dialog.downgrade());
        choose.connect_activated(move |button| {
            let window = button.root().and_downcast::<gtk::Window>();
            let chooser = gtk::FileDialog::builder().title("Choose the Bitwarden CLI").build();
            let (app, dialog) = (app.clone(), dialog.clone());
            glib::spawn_future_local(async move {
                let Ok(file) = chooser.open_future(window.as_ref()).await else { return };
                let Some(path) = file.path() else { return };
                // Build the value first: a borrow inside the call would outlive
                // it and clash with `save`'s own borrow.
                let settings = Settings { cli_path: Some(path), ..app.settings.borrow().clone() };
                save(&app, settings);
                if let Some(dialog) = dialog.upgrade() {
                    dialog.close();
                }
            });
        });
    }
    if settings.cli_path.is_some() {
        let managed = adw::ButtonRow::builder().title("Use the managed CLI").build();
        cli.add(&managed);
        let (app, dialog) = (app.clone(), dialog.downgrade());
        managed.connect_activated(move |_| {
            let settings = Settings { cli_path: None, ..app.settings.borrow().clone() };
            save(&app, settings);
            if let Some(dialog) = dialog.upgrade() {
                dialog.close();
            }
        });
    }

    page.add(&clipboard);
    page.add(&locking);
    page.add(&sync);
    page.add(&desktop);
    page.add(&account);
    if cli_first {
        page.insert(&cli, 0);
    } else {
        page.add(&cli);
    }
    page.add(&about_group());
    dialog.add(&page);
    if cli_first {
        dialog.set_focus(Some(&cli_row));
    }

    // Gather every control into one settings value and save it, at most
    // every 300 ms while a spin button is held.
    let pending: Rc<RefCell<Option<glib::SourceId>>> = Rc::default();
    let apply: Rc<dyn Fn()> = Rc::new({
        let app = app.clone();
        let (clear, follow, follow_delay, idle, screen, sleep, interval, background) = (
            clear.clone(),
            follow.clone(),
            follow_delay.clone(),
            idle.clone(),
            screen.clone(),
            sleep.clone(),
            interval.clone(),
            background.clone(),
        );
        // Reads the controls onto the latest settings when the save fires,
        // so it neither resends an older value nor undoes a change made
        // elsewhere in the meantime, such as choosing a CLI.
        let commit: Rc<dyn Fn()> = Rc::new(move || {
            let current = app.settings.borrow().clone();
            let next = Settings {
                clipboard_clear_secs: clear.value() as u32,
                totp_follow_up: follow.is_active(),
                totp_follow_up_secs: follow_delay.value() as u32,
                lock_after_idle_mins: idle.value() as u32,
                lock_on_screen_lock: screen.is_active(),
                lock_on_suspend: sleep.is_active(),
                sync_interval_mins: interval.value() as u32,
                close_to_background: background.is_active(),
                ..current.clone()
            };
            if next != current {
                save(&app, next);
            }
        });
        move || {
            if let Some(source) = pending.borrow_mut().take() {
                source.remove();
            }
            let (commit, slot) = (commit.clone(), pending.clone());
            let source = glib::timeout_add_local_once(Duration::from_millis(300), move || {
                slot.borrow_mut().take();
                commit();
            });
            *pending.borrow_mut() = Some(source);
        }
    });
    for row in [&clear, &follow_delay, &idle, &interval] {
        let apply = apply.clone();
        row.connect_value_notify(move |_| apply());
    }
    for row in [&follow, &screen, &sleep, &background] {
        let apply = apply.clone();
        row.connect_active_notify(move |_| apply());
    }
    {
        // Weak: the dialog holds this through its button.
        let (app, dialog) = (app.clone(), dialog.downgrade());
        sign_out.connect_clicked(move |button| {
            let closing = dialog.upgrade().map(|d| d.upcast::<adw::Dialog>());
            confirm_sign_out(&app, button.upcast_ref(), closing);
        });
    }
    dialog
}

fn about_group() -> adw::PreferencesGroup {
    let about = adw::PreferencesGroup::builder().title("About").build();
    let version =
        adw::ActionRow::builder().title("Version").subtitle(crate::VERSION).subtitle_selectable(true).build();
    let more = gtk::Button::builder()
        .label("About Countersign")
        .valign(gtk::Align::Center)
        .action_name("app.about")
        .build();
    version.add_suffix(&more);
    about.add(&version);
    about
}

/// Offers the release this Countersign pins in place of the older copy it
/// installed before. The daemon locks the vault once the new copy is checked,
/// so the dialog closes then; a failure stays on the row, in full.
fn update_row(app: &Rc<App>, dialog: &adw::PreferencesDialog, next: &str) -> adw::ActionRow {
    let row = adw::ActionRow::builder()
        .title(format!("Version {next} is available"))
        .subtitle("Installing it locks Countersign")
        .use_markup(false)
        .build();
    let install = busy_button("Install", &[]);
    install.set_valign(gtk::Align::Center);
    row.add_suffix(&install);
    // Weak: the dialog holds this through its button.
    let (app, dialog, row_ref) = (app.clone(), dialog.downgrade(), row.downgrade());
    install.connect_clicked(move |button| {
        button.set_sensitive(false);
        set_button_busy(button, true);
        let (app, dialog, row, button) = (app.clone(), dialog.clone(), row_ref.clone(), button.clone());
        glib::spawn_future_local(async move {
            let result = app.request(Request::InstallCli).await;
            set_button_busy(&button, false);
            match result {
                Ok(_) => {
                    if let Some(dialog) = dialog.upgrade() {
                        dialog.close();
                    }
                }
                Err(e) => {
                    button.set_sensitive(true);
                    if let Some(row) = row.upgrade() {
                        row.set_subtitle(&e.message);
                    }
                }
            }
        });
    });
    row
}

pub(super) fn save(app: &Rc<App>, settings: Settings) {
    *app.settings.borrow_mut() = settings.clone();
    let app = app.clone();
    glib::spawn_future_local(async move {
        match app.request(Request::UpdateSettings { settings }).await {
            Ok(Response::Settings { settings }) => *app.settings.borrow_mut() = settings,
            Ok(_) => {}
            Err(e) => super::window::toast(&e.message),
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gtk::test]
    #[ignore = "needs a display"]
    fn reviewing_starts_at_the_installed_version_without_defaulting_to_install() {
        adw::init().expect("libadwaita");
        let app = App::new(adw::Application::builder().build(), Some(true));
        app.status.borrow_mut().cli =
            CliState::Ready { version: "2026.11.1".into(), managed: true, update: Some("2026.11.2".into()) };
        let normal = build(&app, false);
        assert_eq!(normal.visible_page().unwrap().group(0).unwrap().title(), "Clipboard");

        let review = build(&app, true);
        let cli = review.visible_page().unwrap().group(0).unwrap();
        assert_eq!(cli.title(), "Bitwarden CLI");
        assert_eq!(review.focus(), cli.row(0));
        assert!(review.default_widget().is_none());
        let offer = cli.row(1).and_downcast::<adw::ActionRow>().unwrap();
        assert_eq!(offer.title(), "Version 2026.11.2 is available");
        assert_eq!(offer.subtitle().as_deref(), Some("Installing it locks Countersign"));
    }
}
