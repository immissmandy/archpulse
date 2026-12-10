#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
version=0.1.0
archive="$(pwd)/packaging/arch/archpulse-$version.tar.gz"
staging=$(mktemp -d)
trap 'rm -rf -- "$staging"' EXIT
mkdir "$staging/archpulse-$version"
tar --exclude=.git --exclude=node_modules --exclude=target --exclude=dist --exclude=artifacts --exclude='*.tar.gz' --exclude='*.pkg.tar.zst' --exclude=packaging/arch/src --exclude=packaging/arch/pkg --exclude=packaging/arch/PKGBUILD --exclude=packaging/arch/.SRCINFO -cf - Cargo.toml Cargo.lock README.md SECURITY.md CONTRIBUTING.md CHANGELOG.md LICENSE .gitignore .github apps crates packaging docs scripts tests | tar -xf - -C "$staging/archpulse-$version"
tar --sort=name --mtime='@0' --owner=0 --group=0 --numeric-owner -czf "$archive" -C "$staging" "archpulse-$version"
digest=$(sha256sum "$archive" | cut -d' ' -f1)
python - "$digest" <<'PYCODE'
from pathlib import Path
import sys,re
p=Path('packaging/arch/PKGBUILD')
p.write_text(re.sub(r"sha256sums=\('[^']*'\)","sha256sums=('"+sys.argv[1]+"')",p.read_text()))
PYCODE
(cd packaging/arch && makepkg --printsrcinfo > .SRCINFO)
printf 'Source archive: %s\nSHA256: %s\n' "$archive" "$digest"
