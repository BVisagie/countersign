#!/usr/bin/env bash
# Exercise the installer in a temporary archive with a private command path.
set -euo pipefail

cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
tree=$tmp/countersign
commands=$tmp/commands
export HOME=$tmp/home XDG_BIN_HOME="$tmp/user bin" XDG_DATA_HOME="$tmp/user data"
unset GTK_VERSION GLIBC_VERSION MISSING_VTE OLD_LIBRARIES
licenses=$XDG_DATA_HOME/licenses/countersign
mkdir -p "$tree"/{scripts,bin} "$commands" "$HOME"
cp scripts/install.sh "$tree/scripts/"
cp -R LICENSE data "$tree/"
echo "Test notices" >"$tree/THIRD-PARTY-NOTICES.txt"
for binary in countersign countersignd; do
  install -m755 /dev/null "$tree/bin/$binary"
done
# No system pacman, sudo, pkg-config or cargo can be reached.
for tool in bash dirname install cat; do
  ln -s "$(command -v "$tool")" "$commands/$tool"
done

run_install() {
  local status=0
  rm -rf "$XDG_BIN_HOME" "$XDG_DATA_HOME"
  PATH=$commands "$tree/scripts/install.sh" </dev/null >"$tmp/output" 2>&1 || status=$?
  if [[ $status != "$1" ]]; then
    cat "$tmp/output" >&2
    echo "Expected exit $1, got $status" >&2
    exit 1
  fi
  if ((status)); then
    [[ ! -e $XDG_BIN_HOME && ! -e $XDG_DATA_HOME ]]
  else
    [[ -x $XDG_BIN_HOME/countersign && -x $XDG_BIN_HOME/countersignd ]]
    cmp "$tree/LICENSE" "$licenses/LICENSE"
  fi
}

run_install 1
grep -Fq 'build Countersign from source' "$tmp/output"

cat >"$commands/pacman" <<'STUB'
#!/usr/bin/env bash
[[ $1 == -Q ]] || exit 1
case $2 in
  gtk4) version=${GTK_VERSION:-1:4.22.0-1} ;;
  libadwaita) version=1.10.0-2 ;;
  gtk4-layer-shell) version=1.3.0-1 ;;
  vte4) [[ ! ${MISSING_VTE:-} ]] || exit 1; version=0.76.0-1 ;;
  glibc) version=${GLIBC_VERSION:-2.39-1} ;;
  *) exit 1 ;;
esac
echo "$2 $version"
STUB
cat >"$commands/vercmp" <<'STUB'
#!/usr/bin/env bash
# Require upstream versions without packaging epochs and the exact floors.
case "$*" in
  '4.20.0-1 4.22'|'2.38-1 2.39') echo -1 ;;
  '2.39-1 2.39') echo 0 ;;
  '4.22.0-1 4.22'|'1.10.0-2 1.9'|'1.3.0-1 1.3'|'0.76.0-1 0.76') echo 1 ;;
  *) exit 2 ;;
esac
STUB
chmod +x "$commands"/{pacman,vercmp}

GTK_VERSION=2:4.20.0-1 GLIBC_VERSION=2.38-1 run_install 1
grep -Fq 'gtk4 >= 4.22' "$tmp/output"
grep -Fq 'glibc >= 2.39' "$tmp/output"
MISSING_VTE=1 run_install 1
grep -Fxq '  sudo pacman -S --needed vte4' "$tmp/output"
run_install 0
cmp "$tree/THIRD-PARTY-NOTICES.txt" "$licenses/THIRD-PARTY-NOTICES.txt"
rm "$tree/THIRD-PARTY-NOTICES.txt"
run_install 0 # Older archive

# Build from source without pacman, a notices generator or a glibc check.
rm "$commands"/{pacman,vercmp}
mkdir "$tree/target"
mv "$tree/bin" "$tree/target/release"
run_install 1
grep -Fxq '  pkg-config' "$tmp/output"
grep -Fq 'your package manager' "$tmp/output"

cat >"$commands/cargo" <<'STUB'
#!/usr/bin/env bash
[[ $* == 'build --release --locked' ]] && echo built >target/release/countersign
STUB
cat >"$commands/pkg-config" <<'STUB'
#!/usr/bin/env bash
[[ $1 == --exists ]] && exit 0
case "$*" in
  '--atleast-version=4.22 gtk4'|'--atleast-version=1.9 libadwaita-1'|\
  '--atleast-version=1.3 gtk4-layer-shell-0'|'--atleast-version=0.76 vte-2.91-gtk4')
    [[ ! ${OLD_LIBRARIES:-} ]] ;;
  *) exit 1 ;;
esac
STUB
chmod +x "$commands"/{cargo,pkg-config}
OLD_LIBRARIES=1 run_install 1
for requirement in 'gtk4 >= 4.22' 'libadwaita-1 >= 1.9' 'gtk4-layer-shell-0 >= 1.3' 'vte-2.91-gtk4 >= 0.76'; do
  grep -Fq "$requirement" "$tmp/output"
done
[[ ! -s $tree/target/release/countersign ]]
run_install 0
grep -Fxq built "$XDG_BIN_HOME/countersign"
echo "Installer tests passed."
