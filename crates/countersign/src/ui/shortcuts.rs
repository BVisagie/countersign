//! The keyboard shortcuts dialog (Ctrl+?) and the About dialog.

use adw::prelude::*;

/// Each section's shortcuts: what they do, then the keys in
/// `gtk::accelerator_parse` form, with alternatives separated by spaces.
const SECTIONS: [(&str, &[(&str, &str)]); 5] = [
    (
        "Vault",
        &[
            ("Search", "<ctrl>f slash"),
            ("Move through the results", "Up Down"),
            ("Copy the password, card number or note", "Return"),
            ("Copy the password", "<ctrl>c"),
            ("Copy the username", "<ctrl>b"),
            ("Copy the verification code", "<ctrl>t"),
            ("Open the website", "<ctrl>u"),
            ("New login", "<ctrl>n"),
            ("Sync", "<ctrl>r"),
        ],
    ),
    ("Editing", &[("Edit the item", "<ctrl>e"), ("Save", "<ctrl>s"), ("Cancel", "Escape")]),
    ("Tools", &[("Password generator", "<ctrl>g"), ("Send", "<ctrl><shift>s")]),
    (
        "Quick access",
        &[
            ("Copy the password, card number or note", "Return"),
            ("Copy the username or card security code", "<shift>Return"),
            ("Copy the verification code", "<ctrl>t"),
            ("Open the website", "<ctrl>u"),
            ("Show the item in the main window", "<ctrl>o <ctrl>Return"),
            ("Clear the search, then close", "Escape"),
        ],
    ),
    (
        "Countersign",
        &[
            ("Lock", "<ctrl>l"),
            ("Settings", "<ctrl>comma"),
            ("Keyboard shortcuts", "<ctrl>question"),
            ("Quit, which locks the vault", "<ctrl>q"),
        ],
    ),
];

pub fn present_shortcuts(parent: Option<&gtk::Widget>) {
    let dialog = adw::ShortcutsDialog::new();
    for (title, shortcuts) in SECTIONS {
        let section = adw::ShortcutsSection::new(Some(title));
        for (action, keys) in shortcuts {
            section.add(adw::ShortcutsItem::new(action, keys));
        }
        dialog.add(section);
    }
    dialog.present(parent);
}

pub fn present_about(parent: Option<&gtk::Widget>) {
    let dialog = adw::AboutDialog::builder()
        .application_name("Countersign")
        // Inside the app the mascot is always the theme-colored symbolic icon.
        .application_icon(super::SENTRY_ICON)
        .version(crate::VERSION)
        .developer_name("BVisagie")
        .website(env!("CARGO_PKG_REPOSITORY"))
        .issue_url(concat!(env!("CARGO_PKG_REPOSITORY"), "/issues"))
        .comments(
            "A keyboard-first Bitwarden app for Omarchy, built on the official Bitwarden CLI. \
             An independent project, not affiliated with or endorsed by Bitwarden, Inc.",
        )
        .license_type(gtk::License::Gpl30)
        .build();
    dialog.present(parent);
}
