#!/usr/bin/env bash
# Build the AppImage: the AppImage project's runtime followed by a SquashFS image
# of the staged files. RUNTIME names the downloaded runtime.
set -euo pipefail
runtime=$(realpath "${RUNTIME:?path of the AppImage runtime}")
cd "$(dirname "$0")/../target/packages"

app_id=io.github.mateusrdp.oxicalc
appimage=OxiCalc-$(< stage/VERSION)-x86_64.AppImage
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT

chmod 755 "$dir"
cp -r stage/usr "$dir"
ln -s usr/bin/oxicalc "$dir/AppRun"
ln -s "usr/share/applications/$app_id.desktop" "$dir"
ln -s "usr/share/icons/hicolor/scalable/apps/$app_id.svg" "$dir"
rsvg-convert -w 256 "$dir/$app_id.svg" -o "$dir/.DirIcon"

rm -f "$appimage"
offset=$(stat -c %s "$runtime")
mksquashfs "$dir" "$appimage" -offset "$offset" -root-owned -noappend -comp zstd -quiet -no-progress
dd if="$runtime" of="$appimage" conv=notrunc status=none
chmod 755 "$appimage"
