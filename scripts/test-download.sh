#!/usr/bin/env bash
# Run the published instructions against a local release with a fake curl.
set -euo pipefail

cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export HOME=$tmp PATH="$tmp:$PATH"
sed -n '/^## Install a release$/,/^## Build from source$/p' docs/INSTALL.md |
  awk '/^```/ { if (block) exit; block=1; next } block' >"$tmp/download"
sed -n '/^## Quick start$/,/^2\. /p' README.md |
  sed 's/^   //' | awk '/^```/ { if (block) exit; block=1; next } block' | cmp - "$tmp/download"

cd "$tmp"
cat >curl <<'STUB'
#!/usr/bin/env bash
[[ $1 == -fsSLO ]] && cp "$HOME/${2##*/}" .
STUB
name=countersign-$(uname -m)
mkdir -p "$name/scripts"
cat >"$name/scripts/install.sh" <<'STUB'
#!/usr/bin/env bash
touch "$HOME/installed"
STUB
chmod +x curl "$name/scripts/install.sh"
tar czf "$name.tar.gz" "$name"
sha256sum "$name.tar.gz" >valid

for failure in missing duplicate mismatch download; do
  case $failure in
    missing) sha256sum curl >SHA256SUMS ;;
    duplicate) cat valid valid >SHA256SUMS ;;
    mismatch) sha256sum curl | sed "s/  curl$/  $name.tar.gz/" >SHA256SUMS ;;
    download) rm SHA256SUMS ;;
  esac
  if bash download >/dev/null 2>&1 || [[ -f installed ]]; then
    echo "Expected installation to stop on $failure" >&2
    exit 1
  fi
done
cp valid SHA256SUMS
sha256sum curl >>SHA256SUMS
bash download
[[ -f installed && -z $(ls -A Downloads) ]]
