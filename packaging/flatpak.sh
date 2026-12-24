#!/usr/bin/env bash
# Build the Flatpak bundle from the staged files. Nothing is compiled, so the
# metadata that `flatpak build-init` would write is given here instead: that
# command needs the SDK installed, a download of over 600 MB.
set -euo pipefail
cd "$(dirname "$0")/../target/packages"

app_id=io.github.mateusrdp.oxicalc
runtime=x86_64/26.08
build=$(mktemp -d)
trap 'rm -rf "$build"' EXIT

mkdir "$build/app"
cp -r stage/usr "$build/app/files"
cat > "$build/app/metadata" <<END
[Application]
name=$app_id
runtime=org.freedesktop.Platform/$runtime
sdk=org.freedesktop.Sdk/$runtime
command=oxicalc
END

# The catalog entry through which software centres show the app.
share=$build/app/files/share
appstreamcli compose --no-net --prefix=/ --origin="$app_id" --print-report=full \
    --result-root="$build/app/files" --data-dir="$share/app-info/xmls" \
    --icons-dir="$share/app-info/icons/flatpak" "$build/app/files"

flatpak build-finish "$build/app" \
    --share=ipc --socket=wayland --socket=fallback-x11 --device=dri
flatpak build-export "$build/repo" "$build/app" stable
flatpak build-bundle "$build/repo" "oxicalc-$(< stage/VERSION)-x86_64.flatpak" "$app_id" stable
