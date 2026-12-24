#!/usr/bin/env bash
# Lay out what every package installs, from the release binary built before:
#   target/packages/stage/usr      the files, as they are under /usr
#   target/packages/stage/VERSION  the version, which has no other source
set -euo pipefail
cd "$(dirname "$0")/.."

app_id=io.github.mateusrdp.oxicalc
stage=target/packages/stage
usr=$stage/usr

rm -rf "$stage"
mkdir -p "$stage"
cargo pkgid -p oxicalc-app | sed 's/.*[#@]//' > "$stage/VERSION"

install -Dm755 target/release/oxicalc-app "$usr/bin/oxicalc"
install -Dm644 "packaging/$app_id.desktop" -t "$usr/share/applications"
install -Dm644 "packaging/$app_id.svg" -t "$usr/share/icons/hicolor/scalable/apps"
install -Dm644 LICENSE "$usr/share/doc/oxicalc/copyright"
packaging/licenses.sh > "$usr/share/doc/oxicalc/third-party-licenses"

# The commit's date rather than today's, so that a rebuild gives the same file.
mkdir -p "$usr/share/metainfo"
sed -e "s/@VERSION@/$(< "$stage/VERSION")/" -e "s/@DATE@/$(git log -1 --format=%cs)/" \
    "packaging/$app_id.metainfo.xml.in" > "$usr/share/metainfo/$app_id.metainfo.xml"
