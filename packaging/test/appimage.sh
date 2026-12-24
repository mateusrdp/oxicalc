#!/usr/bin/env bash
# Check the released files against their signed checksums, as a user would, and
# start the AppImage. There is nothing to install or remove.
set -euo pipefail
cd "$(dirname "$0")/../.."

keyring=$(mktemp)
trap 'rm -f "$keyring"' EXIT
gpg --batch --yes --dearmor --output "$keyring" target/site/oxicalc.asc

(
    cd target/packages
    gpgv --keyring "$keyring" SHA256SUMS.asc SHA256SUMS
    sha256sum --check SHA256SUMS
)
chmod +x target/packages/*.AppImage
packaging/test/smoke.sh target/packages/*.AppImage
