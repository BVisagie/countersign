# Contributing

Bug reports, fixes and ideas are welcome. Countersign is built for Omarchy
first; changes for other Hyprland desktops are welcome when they keep Omarchy
working the same.

## Reporting a bug

Open an issue with the bug report form. Never include passwords, session
keys, API keys or anything from your vault. Report security problems
[privately](https://github.com/BVisagie/countersign/security/advisories/new),
as [SECURITY.md](docs/SECURITY.md) describes.

## Building

[INSTALL.md](docs/INSTALL.md#requirements) lists what the build needs. Then:

```bash
cargo build
```

Run these before every commit. CI runs the same:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Versions

Only the release workflow makes an official build: it sets
`COUNTERSIGN_RELEASE` to the tag, and those binaries report `0.1.0`. Any other
build reports a dev version such as `0.1.0+dev.2.30530ac`, two commits after
`v0.1.0` at commit `30530ac`. Uncommitted changes do not show in it.
`Cargo.toml` keeps the last release's number until the next release bumps it.

## Dependency and release checks

Keep routine updates on the seven-day cooldown. Check upstream security
notices promptly. Run `cargo audit` on the updated lockfile and review
the release workflow's two architecture builds. The package script uses
Python 3 and the Rust standard library notices supplied by rustup. Review
`THIRD-PARTY-NOTICES.txt` in the archive when dependencies change. Check
that each license is complete, including bundled components. For crates
that omit their license, verify it at the published revision and include
a version-specific copy as in [the notices generator](scripts/notices.py).

Run `scripts/test-install.sh` and `scripts/test-download.sh` to test the
installer and the published download commands using temporary files.
On a test desktop, check tray startup and host restart, session lock and
suspend/resume before shipping changes to D-Bus or lock handling. Use
a throwaway vault for lock tests.

Before changing either supported Bitwarden CLI version, run both contract
suites against the candidate with the throwaway-account configuration
described in [the CLI contract](crates/countersign-bw/tests/contract.rs).
Run them sequentially because they share the account.

```bash
cargo test --locked -p countersign-bw --test contract -- --ignored
cargo test --locked -p countersign-daemon contract:: -- --ignored --test-threads=1
```

Update both architecture checksums, the pin and the install documentation
together once the tests pass.

## Keep your real vault out of it

Your default Countersign folders belong to your real vault. Run a
development build in isolated folders:

```bash
export COUNTERSIGN_RUNTIME_DIR=/tmp/cs-dev/run XDG_DATA_HOME=/tmp/cs-dev/data XDG_CONFIG_HOME=/tmp/cs-dev/config
```

Quit your installed Countersign first, with `Ctrl+Q` or the tray's **Quit**.
While it runs, launching another build only hands the command to it, and it
answers from your real vault, whatever these folders say.

`COUNTERSIGN_DEMO=1` runs the app on a fictional vault, without the CLI or
an account. Use a throwaway Bitwarden account for anything that needs the
real CLI, including the contract tests in
`crates/countersign-bw/tests/contract.rs` and
`crates/countersign-daemon/src/contract.rs`.

## Rules a change must keep

[AGENTS.md](AGENTS.md) has the full list. The ones that matter most:

- Countersign never implements Bitwarden's encryption, key derivation or
  server API. Every vault operation goes through the official CLI.
- No secret in logs, `Debug` output, process arguments or files.
- `bw serve` listens only on its socket pair, never on a TCP port.
- Editing sends back the complete item from the CLI with the changes
  applied.

## Pull requests

Keep a pull request to one change. Its description says what changed and
how you tested it. Screenshots come from `scripts/screenshots.sh`, which
uses the demo vault.

By contributing, you agree your work is licensed under the
[GPL-3.0-or-later](LICENSE), like the rest of Countersign.
