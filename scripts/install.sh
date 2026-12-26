#!/usr/bin/env bash
# Installs Countersign for the current user: binaries in ~/.local/bin, the
# desktop entry, icons and licenses under ~/.local/share. In a release archive it
# installs the binaries that came in bin/; in a source checkout it builds
# them first. If a library Countersign needs is missing, it offers to install
# it with pacman, which shows what it will install and asks first. Nothing
# else is changed; the Hyprland lines it prints are for you to add.
set -euo pipefail

cd "$(dirname "$0")/.."

# A release archive holds the binaries in bin/.
prebuilt=0
[[ -x bin/countersign && -x bin/countersignd ]] && prebuilt=1

# pkg-config module, Arch package and minimum upstream version.
libraries=(
  "gtk4 gtk4 4.22"
  "libadwaita-1 libadwaita 1.9"
  "gtk4-layer-shell-0 gtk4-layer-shell 1.3"
  "vte-2.91-gtk4 vte4 0.76"
)

if ((prebuilt)); then
  need=run
  libraries+=("glibc glibc 2.39")
  if ! command -v pacman >/dev/null || ! command -v vercmp >/dev/null; then
    echo "The prebuilt release needs Arch's pacman and vercmp to check library versions." >&2
    echo "On other systems, build Countersign from source." >&2
    echo "See https://github.com/BVisagie/countersign/blob/main/docs/INSTALL.md#build-from-source" >&2
    exit 1
  fi
else
  need=build
fi

# Offer to install missing packages. Upgrading individual libraries on Arch
# can leave the system partially upgraded, so handle old versions separately.
check() {
  modules=() packages=()
  local library module package minimum installed comparison have_pkg_config=1
  local -a outdated=()
  if ((!prebuilt)) && ! command -v pkg-config >/dev/null; then
    have_pkg_config=0 modules=(pkg-config) packages=(base-devel)
  fi
  for library in "${libraries[@]}"; do
    read -r module package minimum <<<"$library"
    if ((prebuilt)); then
      if installed=$(pacman -Q "$package" 2>/dev/null); then
        # A packaging epoch (e.g. 1:4.20.0-1) says nothing about the API.
        installed=${installed#* }
        comparison=$(vercmp "${installed#*:}" "$minimum")
        if ((comparison < 0)); then
          outdated+=("$package >= $minimum (found $installed)")
        fi
        continue
      fi
    elif ((have_pkg_config)) && pkg-config --exists "$module"; then
      if ! pkg-config --atleast-version="$minimum" "$module"; then
        outdated+=("$module >= $minimum")
      fi
      continue
    fi
    modules+=("$module >= $minimum") packages+=("$package")
  done
  if ((${#outdated[@]})); then
    echo "Countersign needs newer libraries to $need:" >&2
    printf '  %s\n' "${outdated[@]}" >&2
    if ((${#modules[@]})); then
      echo "Also missing:" >&2
      printf '  %s\n' "${modules[@]}" >&2
    fi
    echo "Update your system, then run this script again." >&2
    exit 1
  fi
}

check
if ((${#packages[@]})); then
  to_install=(sudo pacman -S --needed "${packages[@]}")
  if ! command -v pacman >/dev/null; then
    echo "Countersign needs the following to $need:" >&2
    printf '  %s\n' "${modules[@]}" >&2
    echo "Install them with your package manager, then run this script again." >&2
    exit 1
  fi
  if [[ ! -t 0 ]]; then
    echo "Countersign needs these packages to $need: ${packages[*]}. Install them, then run this script again:" >&2
    echo "  ${to_install[*]}" >&2
    exit 1
  fi
  echo "Countersign needs these packages to $need: ${packages[*]}"
  echo "Installing them with pacman, which asks before it changes anything:"
  if ! "${to_install[@]}"; then
    echo "They were not installed. Install them, then run this script again." >&2
    exit 1
  fi
  check
  if ((${#packages[@]})); then
    echo "Still missing after installing: ${modules[*]}" >&2
    exit 1
  fi
fi

if ((prebuilt)); then
  built=bin
else
  cargo build --release --locked
  built=target/release
fi

bin=${XDG_BIN_HOME:-$HOME/.local/bin}
data=${XDG_DATA_HOME:-$HOME/.local/share}
licenses=$data/licenses/countersign
install -Dm644 LICENSE "$licenses/LICENSE"
# Source checkouts and older releases do not include generated notices.
if [[ -f THIRD-PARTY-NOTICES.txt ]]; then
  install -Dm644 THIRD-PARTY-NOTICES.txt "$licenses/THIRD-PARTY-NOTICES.txt"
fi
install -Dm755 "$built/countersign" "$bin/countersign"
install -Dm755 "$built/countersignd" "$bin/countersignd"
install -Dm644 data/io.github.bvisagie.Countersign.desktop "$data/applications/io.github.bvisagie.Countersign.desktop"
install -Dm644 data/icons/io.github.bvisagie.Countersign.svg "$data/icons/hicolor/scalable/apps/io.github.bvisagie.Countersign.svg"
install -Dm644 data/icons/io.github.bvisagie.Countersign-symbolic.svg "$data/icons/hicolor/symbolic/apps/io.github.bvisagie.Countersign-symbolic.svg"

cat <<'NEXT'
Installed. Open Countersign from your app launcher, or run: countersign

To open quick access with Super+Shift+P and start Countersign when you log in,
add these lines. The key replaces Omarchy's Google Photos shortcut.

  ~/.config/hypr/bindings.lua:   o.rebind("SUPER + SHIFT + P", "Passwords", "countersign --quick")
  ~/.config/hypr/autostart.lua:  o.launch_on_start("countersign --background")
NEXT
