# Changelog

What changed in each Countersign release. The Bitwarden CLI versions are
the ones that release works with and installs.

## 0.4.4

This security update upgrades `zbus` to fix a D-Bus denial-of-service
issue and raises the minimum supported Bitwarden CLI version to
**2026.11.2**.

**Restart after updating** so the background service gets the fix. Install
the update, quit Countersign with `Ctrl+Q` and wait about a minute for the
service to exit. To stop it immediately, run `pkill -x countersignd`.
Then start Countersign again.

- **D-Bus security.** Updated `zbus` to 6.11.1 (and `zbus_utils` to 6.2.2)
  to address
  [RUSTSEC-2026-0740](https://rustsec.org/advisories/RUSTSEC-2026-0740)
  ([GHSA-v9rf-3vmw-55xv](https://github.com/z-galaxy/zbus/security/advisories/GHSA-v9rf-3vmw-55xv)).
- **Bitwarden CLI.** Countersign now requires the official Bitwarden CLI
  **2026.11.2 or newer** and installs 2026.11.2. If you still have an
  older copy installed, choose **Install the official CLI** on the startup
  prompt or update your own `bw` binary to 2026.11.2 or newer.
- **Updated libraries.** Replaced yanked `field-offset` 0.3.7 with 0.3.8
  and applied routine updates past the seven-day cooldown (`libc`, `zip`,
  `ordered-stream`, `rustix`, `smallvec`).

## 0.4.3

If Countersign manages your Bitwarden CLI, you can now see available
updates below **Search vault** after unlocking. Keep typing to search,
or choose **Review version…** to see the installed and available versions
together in Settings. Only **Install** starts the update. Switching to
the new CLI locks the vault.

- **Dismiss with ×** to hide that version until you quit Countersign.
  You can still install it under **Settings → Bitwarden CLI**.
- **Small windows** keep the lock warning in view in Settings and the
  clipboard receipt visible below the item list.

As in 0.4.2, Countersign needs the official Bitwarden CLI 2026.10.1 or
newer and installs 2026.11.2. After updating Countersign, quit it with
`Ctrl+Q` and start it again.

## 0.4.2

This security update fixes a D-Bus issue that could cause Countersign to
miss session lock or sleep notifications. It also improves recovery if the
connection to logind drops.

**Restart after updating** so the background service gets the fix. Install
the update, quit Countersign with `Ctrl+Q` and wait about a minute for the
service to exit. To stop it immediately, run `pkill -x countersignd`.
Then start Countersign again.

- **Automatic locking.** Updated zbus and the tray library to address
  [GHSA-pw6x-mf6v-82h4](https://github.com/z-galaxy/zbus/security/advisories/GHSA-pw6x-mf6v-82h4).
  Countersign reconnects when a logind subscription ends. If a working
  sleep watch disappears while suspend locking is enabled, Countersign
  locks the vault.
- **Bitwarden CLI.** If Countersign manages your CLI, choose **Install**
  under **Settings → Bitwarden CLI** to update to **2026.11.2**. Installing
  the CLI locks the vault. The minimum supported version remains 2026.10.1.
- **Installation.** The download instructions verify the selected archive
  in a fresh directory. The installer checks minimum library versions.
  Archives include dependency notices and build details, and GitHub
  provides signed build provenance for both architectures.

## 0.4.1

Updates the libraries Countersign is built with, fixing three advisories in
`serde_json`. Nothing else changes. Like 0.4.0, it needs the official
Bitwarden CLI 2026.10.1 or newer and installs 2026.11.1.

To update, install it as before, then quit Countersign with `Ctrl+Q`.
Its background service stops about a minute later; start Countersign after
that, or run `pkill -x countersignd` to stop the service at once. The
background service has the fixes only once it has restarted.

- **Updated libraries**: `serde_json` 1.0.157 fixes RUSTSEC-2026-0649,
  RUSTSEC-2026-0650 and RUSTSEC-2026-0659. Countersign reads JSON only from
  programs and files on your own computer, never from the network, but
  0.4.0 was built with the affected version.
- **No yanked libraries**: `serde`, `sha2` and `pin-project-lite` move off
  releases their authors withdrew.

## 0.4.0

Moves the sidebar and the keyboard shortcuts onto libadwaita's own widgets,
and installs the Bitwarden CLI 2026.11.1. It needs the official Bitwarden
CLI 2026.10.1 or newer, and now GTK 4.22, libadwaita 1.9 and
gtk4-layer-shell 1.3 or newer, which an up-to-date Omarchy has.

To update, install it as before, then quit Countersign with `Ctrl+Q`.
Its background service stops about a minute later; start Countersign after
that, or run `pkill -x countersignd` to stop the service at once. Until it
stops, the new app keeps working with the old service. If Countersign
installed your Bitwarden CLI, choose **Install** next to 2026.11.1 under
**Settings → Bitwarden CLI** when you are ready. Installing it locks
Countersign; until then it keeps using 2026.10.1.

- **The sidebar** groups the vault, folders, each organization, and Archive
  and Trash into sections with headings.
- **Folder menu**: a folder's **Rename** and **Delete** open with a
  right-click, a long press, the Menu key or `Shift+F10`.
- **Nested folders** show their parent folder beneath their name.
- **Keyboard shortcuts** (`Ctrl+?`) can be searched, with a tab for each
  section.
- **Quick access closes properly** when Hyprland closes it, for example
  when its monitor is unplugged, and opens again the next time.
- **Bitwarden CLI 2026.11.1** is the release Countersign installs.
- **Updated libraries**, including a fix for a crash in the `url` library
  (RUSTSEC-2026-0592). Building from source now uses the tested library
  versions, and the project checks them against RustSec's advisories every
  week.

## 0.3.0

Lets you choose what the editor generates. It needs the official Bitwarden
CLI 2026.10.1 or newer, and installs 2026.10.1 when you let it.

To update, install it as before, then quit Countersign with `Ctrl+Q` and
start it again. The app and its background service talk to each other as
before, so there is no need to stop the service first.

- **The generator in the editor**: the password field's generate button
  opens the generator instead of filling the field at once. Choose a
  password or a passphrase, its length and characters or its words;
  **Use** fills the field and **Cancel** leaves it as it was. The editor
  and the Generator page share their options.
- **No surprise replacement**: generating no longer overwrites a password
  until you choose **Use**.

## 0.2.0

Adds Bitwarden's archive and fixes a folder that was not there. It needs the
official Bitwarden CLI 2026.10.1 or newer, and installs 2026.10.1 when you let
it.

To update, quit Countersign, run `pkill -x countersignd`, then install. The
app and its background service changed together, so the new app cannot use
the old service. If it says they are different versions, quit it, run
`pkill -x countersignd`, and open it again.

- **Archive**: archived items have their own row above Trash, and stay out
  of All items, search and quick access, as in the web vault. The item's
  menu offers **Archive** and **Unarchive**, with an Undo. Archiving needs
  Bitwarden Premium.
- **Archived items in the trash** now show there. They were in no list
  before.
- **No extra "No Folder"**: the CLI's own entry no longer shows in the
  sidebar or the editor as if it were a folder.
- **The main menu** moved beside the name at the top of the sidebar, so it
  is there on every page.
- **Cancel and Save** stay with the form on a wide window, away from the
  window's close button.
- **Quitting asks first**: the close button, `Ctrl+Q` and the tray's
  **Quit** no longer throw away an edit without asking.
- **The version** shows before the vault opens and in Settings, and any
  build but an official release says it is a dev build.
- **Long email addresses** fit in the sidebar.
- **Items show their latest change**: reading an item straight after
  changing it no longer shows the old version, or undoes the change with
  the next edit.

Known limitations:

- If Premium ends, the CLI cannot list archived items, so they stay in the
  web vault until they are unarchived there.
- Attachments and file Sends are built but not yet tried on a Premium
  account.
- The ARM build is built and tested automatically, and starts on the demo
  vault, but has not yet been tried on an ARM computer.
- SSH keys cannot be created, and an existing key's key material cannot be
  changed, because the official CLI cannot generate or import keys.

## 0.1.0

The first release, for Omarchy on x86_64 and ARM (aarch64). It works with
the official Bitwarden CLI 2026.10.0 or newer, and installs 2026.10.1 when
you let it.

- **Quick access**: a launcher-style overlay that copies a password in a
  few keystrokes, recent items first, with the item's one-time code copied
  a few seconds after its password.
- **The whole vault**: logins, cards, identities, notes and SSH keys, with
  folders, organization collections, favorites, trash, live verification
  codes and a password and passphrase generator.
- **Editing**: create and edit logins, cards, identities and notes, with
  websites and custom fields; manage folders and attachments, move items to
  an organization, and trash, restore or delete forever.
- **Send**: share text or a file through Bitwarden Send.
- **A clipboard that cleans up**: copies clear after 30 seconds and are
  kept out of Omarchy's clipboard history.
- **Locking**: on request, after inactivity, when the screen locks and
  before sleep.
- **Omarchy's look**: the active theme's palette and Hyprland's rounding,
  light or dark, following theme changes.
- **The official CLI, installed for you**: checked against a SHA-256
  recorded in Countersign's source, and updated from Settings when a
  Countersign release raises the pinned version.

Known limitations:

- Attachments and file Sends are built but not yet tried on a Premium
  account.
- The ARM build is built and tested automatically, and starts on the demo
  vault, but has not yet been tried on an ARM computer.
- SSH keys cannot be created, and an existing key's key material cannot be
  changed, because the official CLI cannot generate or import keys.
