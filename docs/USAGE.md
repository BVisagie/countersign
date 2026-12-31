# Using Countersign

## First run

1. **The Bitwarden CLI.** Bitwarden's own command-line program does the
   encryption and talks to Bitwarden's servers; Countersign never does
   either. If Countersign cannot find a suitable copy, it offers to install
   the official one; see [INSTALL.md](INSTALL.md#the-bitwarden-cli).
2. **Sign in.** Choose your server: **US cloud**, **EU cloud** or
   **Self-hosted** (enter its address). Then either:
   - **Sign in with email.** The official CLI asks for your email, master
     password and two-step code, in a terminal inside Countersign. When it
     succeeds, the vault opens without typing the password again. You can
     paste your password there with **Ctrl+V** or the paste button; a
     paste never presses Enter for you. The CLI's two-step login works
     with an authenticator app, email codes or a YubiKey OTP. It can't use
     a security key, passkey or Duo: if those are your account's only
     two-step methods, use an API key.
   - **Use an API key.** Enter the personal API key from the Bitwarden web
     vault (**Settings → Security → Keys**). You still unlock with your
     master password.
3. **Unlock** with your master password.

Opening the vault can take a few seconds, longest the first time. Until it
opens, or Countersign asks you to try again, the unlock form, quick access
and the vault's shortcuts take no input. Quitting still works, and locks the
vault.

Your session lives in Countersign's background service, `countersignd`,
which the app starts when needed. The app receives secrets only to show or
edit them: an item's notes and live verification code when you open it, a
field you reveal, a password you generate, and the whole item or Send when
you edit it.

## Quick access

Press your binding (`Super+Shift+P` if you used the suggested one) and type a
few letters of a name, username or website. Before you type, the items you
copied most recently come first. When the vault is locked, quick access asks
for your master password.

| Key | Action |
| --- | --- |
| `Enter` | Copy the password, card number, note or SSH public key |
| `Shift+Enter` | Copy the username or card security code |
| `Ctrl+C` / `Ctrl+B` / `Ctrl+T` | Copy the password / username / verification code (on a card: number / cardholder name / security code) |
| `Ctrl+U` | Open the website |
| `Ctrl+O` or `Ctrl+Enter` | Show the item in the main window |
| `↑` `↓`, `Ctrl+N` / `Ctrl+P`, `Ctrl+J` / `Ctrl+K`, `Page Up` / `Page Down` | Move through the results |
| `Ctrl+L` | Lock |
| `Esc` | Clear the search, then close |

`Enter` on an item with nothing to copy, such as an identity, shows it in the
main window instead.

## The main window

The sidebar filters the vault: all items, favorites, each item type, your
folders, organization collections, the archive and the trash. Folders nest
as they do in Bitwarden: a folder named `Work/Clients` shows as **Clients**,
with **Work** beneath its name, when a folder named `Work` exists. The
password generator and Send stay at the foot of the sidebar. The main menu
is the **≡** button beside the name at the top of the sidebar; when the
window is too narrow for the sidebar, it moves next to the search box.

Search covers what the sidebar shows. When a search in a folder or a type
finds nothing, **Search all items** widens it.

If Countersign has a newer official Bitwarden CLI for the copy it manages,
and your current copy is still supported, a notice appears below **Search
vault** after you unlock. You can keep typing. **Review version…** opens
Settings at **Bitwarden CLI**. Only **Install** starts the update, which
locks Countersign when it switches versions. **×** hides the notice for that
version until you quit Countersign. You can still install it in Settings. If
an update raises the minimum CLI version above your copy, Countersign asks
you to install or choose a newer CLI before unlocking.

Select an item to see it. Passwords, card numbers, security codes and
hidden fields stay masked until you press the eye button, and hide again
after a minute. Notes show in full, except on items that ask for the master
password. Verification codes show and count down live (they need Bitwarden
Premium).
Revealed passwords color digits and symbols, as the generator does.
Each field has a copy button, which shows a check once it copies. Websites
open in your browser, and the item shows its password history and
attachments. The star beside the item's name adds or removes the favorite,
and its folder chip opens the folder. A verification code turns the warning
color in its last five seconds.

| Key | Action |
| --- | --- |
| `Ctrl+F` or `/` | Search; `↑` `↓` move through the results |
| `Enter` | Copy the selected item's password, card number or note |
| `Ctrl+C` / `Ctrl+B` / `Ctrl+T` | Copy the password / username / verification code |
| `Ctrl+U` | Open the website |
| `Ctrl+N` | New login |
| `Ctrl+E` | Edit the item |
| `Ctrl+G` | Password generator |
| `Ctrl+Shift+S` | Send |
| `Ctrl+R` | Sync |
| `Ctrl+L` | Lock |
| `Ctrl+,` | Settings |
| `Ctrl+?` | Keyboard shortcuts |
| `Ctrl+Q` | Quit |

## Copying

- Copying from your vault happens in the background service; the value
  never passes through the app. Generated passwords are the exception: the
  app already holds them and hands them to the service to copy.
- A copy clears itself after 30 seconds, unless something else has replaced
  it on the clipboard by then.
- Copies are marked so clipboard history, including Omarchy's, skips them.
- The bar at the bottom of the window shows what you copied and counts
  down.
- **The code after the password.** When you copy the password of a login
  that has a verification code, the code replaces it on the clipboard five
  seconds later, ready for the next prompt. **Keep password**, in the bar or
  the notification, stops that. Verification codes need Bitwarden Premium.
- Copies made while the main window is not focused, for example from quick
  access, show a desktop notification. It goes away when the copy clears.
- Locking clears Countersign's copy straight away.

All of this covers the copies Countersign makes: its copy buttons, `Enter`
and the copy shortcuts. Text you select and copy yourself, for example in
the editor, is an ordinary copy: it is not marked for clipboard history and
is not cleared.

## Editing

- **New items.** The **+** button above the list offers a new login, card,
  identity or note; `Ctrl+N` starts a login. A new item goes into the
  folder you are viewing.
- **Edit an item** with the pencil button above its details, or `Ctrl+E`.
  The editor covers the name, folder, favorite, **Ask for the master
  password**, the item's own fields, websites, notes and custom fields
  (text, hidden or checkbox). The password field's generate button opens
  the generator, where you choose a password or passphrase and its
  options; **Use** puts the value in the field, and **Cancel** leaves the
  field as it was. Save or cancel at the top, or press `Ctrl+S` or `Esc`.
  Cancelling asks first if you changed anything.
- **SSH keys** show their public key and fingerprint; the key itself cannot
  be changed. Everything else can.
- While you edit, syncs leave your draft alone. Quitting asks before it
  throws your edits away. Locking throws them away without asking.
- **More actions** are in the **⋮** menu: add or remove a favorite, **Add
  attachment…**, **Move to organization…**, **Archive** and **Move to
  trash**. Moving to an organization needs at least one collection and cannot be undone from
  Countersign. Attachments need Bitwarden Premium. **Undo**, in the message
  that follows, takes an item back out of the trash or the archive.
- **Archive.** Bitwarden keeps archived items out of the vault, so they do
  not show in All items, search or quick access. Pick **Archive** in the
  sidebar to see them; they can still be read, copied and edited there, and
  the menu offers **Unarchive**. Archiving needs Bitwarden Premium.
- **In the trash**, the menu offers **Restore** and **Delete forever…**.
- **Delete an attachment** with the bin button on its row.
- **Folders.** The **+** button offers **New folder…**. To rename or delete a
  folder, right-click it in the sidebar, press the menu key or `Shift+F10`
  on it, or use the main menu while it is shown. Deleting a folder keeps its
  items, which move to **No folder**.

Items set to ask for the master password ask for it before they can be
edited.

## Send

**Send**, at the foot of the sidebar or `Ctrl+Shift+S`, shares text or a file through Bitwarden Send, end-to-end
encrypted. The list takes a few seconds to load the first time.

- **+** creates a **Text Send** or a **File Send**. File Sends can be up to
  500 MB and need Bitwarden Premium.
- Choose when it deletes itself (one hour to 30 days, seven days by default),
  a maximum number of views, a password, whether to hide your email, and
  private notes. Text can be hidden until the recipient chooses to show it.
- Creating a Send copies its link.
- Each Send has a link button that copies its link, and a **⋮** menu with
  **Edit…**, **Remove password** and **Delete…**.
- **Editing a Send with a password.** Type the password again to keep it, or
  a new one to change it; the Bitwarden CLI cannot keep a password it is not
  given. Turn off **Require a password** to remove it.

## Password generator

**Generator**, at the foot of the sidebar, or `Ctrl+G`. Make a password (5
to 128 characters, with the character sets and minimums you choose) or a
passphrase (3 to 20 words). It starts with a 20-character password and
remembers the options you choose. The editor's generate button opens the
same generator with the same options, and a change made in either place
shows in the other. Digits and symbols are colored so similar characters
are easier to tell apart. **Copy** clears like any other copy.

## Locking

Lock with `Ctrl+L`, the tray's **Lock**, or `countersign --lock`. Quitting
locks the vault too, whether with `Ctrl+Q`, the tray's **Quit**, or closing
the window with **Keep running when closed** off.
Countersign also locks:

- after 15 minutes without using it,
- when your screen locks, through Hyprland or logind,
- before the computer sleeps.

**Lock before sleep** depends on logind. If Countersign loses a working
sleep subscription while this setting is on, it locks the vault and tries
to reconnect. If your system lacks logind, lock manually before suspending.

Locking clears Countersign's copy, closes any editor and forgets the shown
item and generated password.

Closing the window keeps Countersign running, so quick access opens
instantly, and leaves the vault as it is.

## Syncing

Countersign syncs when you unlock, every 10 minutes after that, and when you
press `Ctrl+R`. The sidebar shows when it last synced.

## Settings

Open them with `Ctrl+,` or the menu. Changes apply as you make them.

| Setting | Default | Notes |
| --- | --- | --- |
| Clear after | 30 seconds | 5 to 600 |
| Copy the verification code next | On | The code after the password |
| Code follows after | 5 seconds | Always shorter than **Clear after** |
| Lock after inactivity | 15 minutes | 0 never locks for inactivity |
| Lock with the screen | On | |
| Lock before sleep | On | |
| Sync every | 10 minutes | 0 syncs only when unlocking |
| Keep running when closed | On | Off quits, and locks, when you close the window |

**Desktop** has the Hyprland lines with copy buttons. **Account** signs you
out. **Bitwarden CLI** shows the CLI in use and lets you choose another; see
[INSTALL.md](INSTALL.md#use-your-own-cli). After a Countersign update
that pins a newer CLI, it also offers to install that release; see
[INSTALL.md](INSTALL.md#versions). **About** shows the version you are
running, which you can copy into a bug report. A build that did not come from
a release says `+dev` after the number.

## The tray

The tray icon shows whether the vault is open. Click it for the main window,
or middle-click for quick access. Its menu has **Open Countersign**, **Quick
access**, **Lock** and **Quit**.

## Signing out

**Settings → Account → Sign out…**, or **Sign out…** in the main menu.
Countersign forgets the account on this computer; your vault stays on
Bitwarden's servers.
