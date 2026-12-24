#!/usr/bin/env bash
# Import the signing key from $SIGNING_KEY and prove that it signs unattended.
# gpg names the key it imports but never prints it.
set -euo pipefail

fail() {
    echo "::error::$1 See docs/PACKAGING.md, \"Signing key\"." >&2
    exit 1
}

[[ -n ${SIGNING_KEY:-} ]] || fail "The secret SIGNING_KEY is missing."
gpg --batch --import <<< "$SIGNING_KEY" || fail "The secret SIGNING_KEY is not a GnuPG key."
gpg --batch --pinentry-mode error --output /dev/null --sign /dev/null ||
    fail "The key in SIGNING_KEY cannot sign: it must be a secret key without a passphrase."
