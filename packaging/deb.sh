#!/usr/bin/env bash
# Build the Debian package from the staged files.
set -euo pipefail
cd "$(dirname "$0")/../target/packages"

version=$(< stage/VERSION)
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT

chmod 755 "$root"
cp -r stage/usr "$root"
mkdir "$root/DEBIAN"
sed -e "s/@VERSION@/$version/" -e "s/@SIZE@/$(du -sk "$root/usr" | cut -f1)/" \
    ../../packaging/deb.control.in > "$root/DEBIAN/control"
(cd "$root" && find usr -type f -exec md5sum {} + > DEBIAN/md5sums)

dpkg-deb --root-owner-group -Zxz --build "$root" "oxicalc_${version}_amd64.deb"
