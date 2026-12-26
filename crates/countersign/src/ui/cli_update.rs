//! The daemon offers a pinned release in Settings. Point to it from the
//! item list without interrupting an unlock or a search.

use std::cell::RefCell;

use countersign_ipc::CliState;
use gtk::prelude::*;

/// Shared with Settings. The daemon decides which release it can install.
pub(super) fn offered(cli: &CliState) -> Option<&str> {
    match cli {
        CliState::Ready { managed: true, update: Some(next), .. } => Some(next),
        _ => None,
    }
}

#[derive(Default)]
struct State {
    shown: Option<String>,
    // Keep this across locks, reconnects and closing to the tray.
    dismissed: Option<String>,
}

impl State {
    /// Returns whether the row needs updating. A sync often reports the
    /// same offer again.
    fn update(&mut self, cli: &CliState, in_vault: bool, editing: bool) -> bool {
        let next = offered(cli).filter(|&v| in_vault && !editing && self.dismissed.as_deref() != Some(v));
        if self.shown.as_deref() == next {
            return false;
        }
        self.shown = next.map(str::to_owned);
        true
    }

    fn dismiss(&mut self) {
        if let Some(version) = self.shown.take() {
            self.dismissed = Some(version);
        }
    }
}

pub(super) struct Notice {
    pub root: gtk::Box,
    pub review: gtk::Button,
    pub dismiss: gtk::Button,
    subtitle: gtk::Label,
    state: RefCell<State>,
}

impl Notice {
    pub fn new() -> Self {
        let title = super::label("Bitwarden CLI update", &["cs-update-title"]);
        let subtitle = super::label("", &["cs-update-version"]);
        let text = gtk::Box::new(gtk::Orientation::Vertical, 1);
        text.set_hexpand(true);
        for label in [&title, &subtitle] {
            label.set_wrap(true);
            label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
            text.append(label);
        }
        let content = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        content.append(&gtk::Image::from_icon_name("view-refresh-symbolic"));
        content.append(&text);
        let review = gtk::Button::builder().child(&content).hexpand(true).css_classes(["flat"]).build();
        let dismiss =
            super::icon_button("window-close-symbolic", "Dismiss this update until Countersign quits");
        let root = gtk::Box::new(gtk::Orientation::Horizontal, 2);
        root.add_css_class("cs-cli-update");
        root.set_visible(false);
        root.append(&review);
        root.append(&dismiss);
        Self { root, review, dismiss, subtitle, state: RefCell::default() }
    }

    pub fn update(&self, cli: &CliState, in_vault: bool, editing: bool) {
        if !self.state.borrow_mut().update(cli, in_vault, editing) {
            return;
        }
        let next = self.state.borrow().shown.clone();
        if let Some(next) = &next {
            self.subtitle.set_label(&format!("Review version {next}…"));
            self.review.update_property(&[gtk::accessible::Property::Label(&format!(
                "Review Bitwarden CLI update to version {next}"
            ))]);
        }
        self.root.set_visible(next.is_some());
    }

    pub fn is_current(&self, cli: &CliState) -> bool {
        self.root.is_mapped() && offered(cli).is_some_and(|v| self.state.borrow().shown.as_deref() == Some(v))
    }

    pub fn dismiss(&self) {
        self.state.borrow_mut().dismiss();
        self.root.set_visible(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn managed(next: &str) -> CliState {
        CliState::Ready { version: "2026.11.1".into(), managed: true, update: Some(next.into()) }
    }

    #[test]
    fn only_a_managed_cli_with_an_offer_qualifies() {
        assert_eq!(offered(&managed("2026.11.2")), Some("2026.11.2"));
        for cli in [
            CliState::Ready { version: "2026.11.1".into(), managed: false, update: Some("2026.11.2".into()) },
            CliState::Ready { version: "2026.11.2".into(), managed: true, update: None },
            CliState::Checking,
            CliState::Missing,
            CliState::Installing,
            CliState::Unsupported { found: "1".into(), minimum: "2".into() },
            CliState::Failed { message: "Unavailable".into() },
        ] {
            assert_eq!(offered(&cli), None);
        }
    }

    #[test]
    fn the_offer_waits_for_the_vault_and_stays_out_of_edits() {
        let mut state = State::default();
        let cli = managed("2026.11.2");
        assert!(!state.update(&cli, false, false));
        assert!(state.update(&cli, true, false));
        assert_eq!(state.shown.as_deref(), Some("2026.11.2"));
        // A sync or failed download leaves the existing offer in place.
        assert!(!state.update(&cli, true, false));
        assert!(state.update(&managed("2026.12.0"), true, false));
        assert_eq!(state.shown.as_deref(), Some("2026.12.0"));
        assert!(state.update(&CliState::Checking, true, false));
        assert_eq!(state.shown, None);
        assert!(state.update(&cli, true, false));
        assert!(state.update(&cli, true, true));
        assert_eq!(state.shown, None);
        assert!(!state.update(&cli, true, true));
        assert!(state.update(&cli, true, false));
        // Installation locks for the switch, then the new CLI has no offer.
        assert!(state.update(&cli, false, false));
        let installed = CliState::Ready { version: "2026.11.2".into(), managed: true, update: None };
        assert!(!state.update(&installed, true, false));
        assert_eq!(state.shown, None);
    }

    #[test]
    fn dismissal_lasts_for_this_release_until_quit() {
        let mut state = State::default();
        let cli = managed("2026.11.2");
        state.update(&cli, true, false);
        state.dismiss();
        assert_eq!(state.shown, None);
        assert!(!state.update(&cli, true, false));
        assert!(!state.update(&cli, false, false));
        assert!(!state.update(&CliState::Checking, false, false));
        assert!(!state.update(&cli, true, false));
        assert!(state.update(&managed("2026.12.0"), true, false));
        assert_eq!(state.shown.as_deref(), Some("2026.12.0"));
        assert!(State::default().update(&cli, true, false));
    }
}
