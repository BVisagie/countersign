#!/usr/bin/env python3
"""Print third-party notices for a native release, using Cargo's locked sources."""

import json
import re
import subprocess
from html.parser import HTMLParser
from pathlib import Path


def output(*args):
    return subprocess.check_output(args, text=True).strip()


def packages():
    host = re.search(r"^host: (.+)$", output("rustc", "-Vv"), re.M)[1]
    # cargo metadata alone includes dev dependencies. Use the same feature
    # resolution and normal/build edges as the two binaries built together.
    tree = output("cargo", "tree", "--locked", "--workspace", "--target", host,
                  "--edges", "normal,build", "--prefix", "none", "--format", "{p}")
    wanted = {tuple(line.split()[:2]) for line in tree.splitlines() if line}
    metadata = json.loads(output("cargo", "metadata", "--locked", "--format-version", "1",
                                 "--filter-platform", host))
    for package in metadata["packages"]:
        key = (package["name"], "v" + package["version"])
        if key in wanted:
            wanted.remove(key)
            if package["id"] not in metadata["workspace_members"]:
                yield package
    if wanted:
        raise SystemExit(f"Unknown packages in the release tree: {sorted(wanted)}")


def notices(package):
    name, version = package["name"], package["version"]
    if package["source"] != "registry+https://github.com/rust-lang/crates.io-index":
        raise SystemExit(f"Review the source and license for {name} {version}")
    root = Path(package["manifest_path"]).parent
    files = sorted(path for path in root.rglob("*") if path.is_file() and
                   re.match(r"(licen[cs]e|unlicense|copying|copyright|notice|third.party)([._-]|$)",
                            path.name, re.I))
    # These two crates omit the workspace license. The MIT text is identical
    # in pentamassiv/gtk4-layer-shell-gir at the two published revisions.
    if (name, version) in {
        ("gtk4-layer-shell", "0.9.0"),      # c9ff4ba89735403e343c3503caf99e2dccdf4e16
        ("gtk4-layer-shell-sys", "0.7.0"),  # d7171e60419971440cf29b05f32079690eb0f339
    }:
        files.append(Path("data/gtk4-layer-shell-gir.LICENSE"))
    if not package["license"] or not files:
        raise SystemExit(f"Missing license for {name} {version}. Review its published source.")
    print(f"\n=== {name} {version} ({package['license']}) ===")
    print(f"Source: https://crates.io/api/v1/crates/{name}/{version}/download")
    for path in files:
        print(f"\n--- {path.relative_to(root) if path.is_absolute() else path} ---")
        print(path.read_text(encoding="utf-8").rstrip())


class RustNotices(HTMLParser):
    """Keep the text of rustup's library notices, including bundled components."""

    def handle_data(self, data):
        print(data, end="")


print("Countersign third-party notices")
print("Unmodified Rust crates used to build this release, including build tools.")
print("The release source contains Cargo.lock with checksums for the archives below.")
for package in sorted(packages(), key=lambda p: (p["name"], p["version"])):
    notices(package)

sysroot = Path(output("rustc", "--print", "sysroot"))
version = output("rustc", "--version").split()[1]
print(f"\n=== Rust standard library {version} ===")
print(f"Source: https://github.com/rust-lang/rust/tree/{version}/library")
parser = RustNotices()
parser.feed((sysroot / "share/doc/rust/COPYRIGHT-library.html").read_text(encoding="utf-8"))
parser.close()
