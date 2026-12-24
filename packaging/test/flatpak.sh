#!/usr/bin/env bash
# Install OxiCalc for this user from a local copy of the Flatpak repository, start
# it and remove it. The runtime comes from Flathub.
set -euo pipefail
cd "$(dirname "$0")/../.."
app_id=io.github.mateusrdp.oxicalc

ref=$(mktemp --suffix=.flatpakref)
trap 'rm -f "$ref"' EXIT
sed "s|^Url=.*|Url=file://$PWD/target/site/flatpak|" target/site/oxicalc.flatpakref > "$ref"

flatpak install --user --noninteractive "$ref"
packaging/test/smoke.sh dbus-run-session flatpak run "$app_id"
flatpak uninstall --user --noninteractive "$app_id"
! flatpak info --user "$app_id" 2>/dev/null
