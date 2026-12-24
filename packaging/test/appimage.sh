#!/usr/bin/env bash
# Start the AppImage. There is nothing to install or remove.
set -euo pipefail
cd "$(dirname "$0")/../.."

sha256sum --check --ignore-missing target/packages/SHA256SUMS
chmod +x target/packages/*.AppImage
packaging/test/smoke.sh target/packages/*.AppImage
