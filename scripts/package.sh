#!/usr/bin/env bash
# Builds a release and packs it for a GitHub release, in dist/:
#
#   countersign-<arch>.tar.gz  the binaries, desktop entry, icons, licenses,
#                              build details and installer in countersign-<arch>/
#   SHA256SUMS                 its checksum, for `sha256sum -c`
#
# The names carry no version, so the same commands download, unpack and
# install any release: releases/latest/download/countersign-x86_64.tar.gz
# always names the latest build for that architecture.
set -euo pipefail

cd "$(dirname "$0")/.."

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
# The commit's time, for the archive's file times. Assigned on its own so a
# git failure stops the script.
stamp=$(git log -1 --format=%ct)
arch=$(uname -m)
archive=countersign-$arch.tar.gz
stage=dist/countersign-$arch

cargo build --release --locked

rm -rf dist
install -Dm755 target/release/countersign "$stage/bin/countersign"
install -Dm755 target/release/countersignd "$stage/bin/countersignd"
install -Dm755 scripts/install.sh "$stage/scripts/install.sh"
install -Dm644 data/io.github.bvisagie.Countersign.desktop "$stage/data/io.github.bvisagie.Countersign.desktop"
install -Dm644 data/icons/io.github.bvisagie.Countersign.svg "$stage/data/icons/io.github.bvisagie.Countersign.svg"
install -Dm644 data/icons/io.github.bvisagie.Countersign-symbolic.svg "$stage/data/icons/io.github.bvisagie.Countersign-symbolic.svg"
install -Dm644 LICENSE "$stage/LICENSE"
python3 scripts/notices.py >"$stage/THIRD-PARTY-NOTICES.txt"
{
  git rev-parse HEAD
  echo "Base: ${BUILD_BASE:-local build}"
  sha256sum Cargo.lock
  rustc -Vv
  cargo --version
  # Only inventory the disposable release container, never a developer desktop.
  if [[ -n ${BUILD_BASE:-} ]]; then
    LC_ALL=C pacman -Q
  fi
} >"$stage/BUILD-INFO.txt"

# The same commit gives the same file list, order, owners and times.
tar -C dist --sort=name --owner=0 --group=0 --numeric-owner \
  --mtime="@$stamp" -czf "dist/$archive" "${stage#dist/}"
rm -rf "$stage"
(cd dist && sha256sum "$archive" >SHA256SUMS)

echo "Packed dist/$archive for Countersign $version"
