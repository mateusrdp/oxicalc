#!/usr/bin/env bash
# Build the RPM package from the staged files.
set -euo pipefail
cd "$(dirname "$0")/../target/packages"

top=$(mktemp -d)
trap 'rm -rf "$top"' EXIT

# The binary goes in untouched: it is stripped already, and every package must
# hold the same one.
rpmbuild -bb ../../packaging/oxicalc.spec \
    --define "_topdir $top" --define "_rpmdir $PWD" \
    --define "_build_name_fmt %%{NAME}-%%{VERSION}-%%{RELEASE}.%%{ARCH}.rpm" \
    --define "debug_package %{nil}" --define "__os_install_post %{nil}" \
    --define "_build_id_links none" --define "_binary_payload w19.zstdio" \
    --define "version $(< stage/VERSION)" --define "stage $PWD/stage"
