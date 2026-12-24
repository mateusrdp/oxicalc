#!/usr/bin/env bash
# Sign Android packages in place with the key in $ANDROID_KEY, or without any
# argument only check that the key can be used:
#   packaging/sign-apk.sh [<file>.apk…]
# $ANDROID_KEY holds an unencrypted private key and its certificate, both PEM.
set -euo pipefail

fail() {
    echo "::error::$1 See docs/PACKAGING.md, \"Android key\"." >&2
    exit 1
}

[[ -n ${ANDROID_KEY:-} ]] || fail "The secret ANDROID_KEY is missing."
keys=$(mktemp -d)
trap 'rm -r "$keys"' EXIT
# openssl's own messages could quote its input, so they are not shown.
openssl pkcs8 -topk8 -nocrypt -outform DER -out "$keys/key" <<< "$ANDROID_KEY" 2>/dev/null ||
    fail "The secret ANDROID_KEY holds no private key without a passphrase."
openssl x509 -out "$keys/certificate" <<< "$ANDROID_KEY" 2>/dev/null ||
    fail "The secret ANDROID_KEY holds no certificate."
[[ $(openssl pkey -inform DER -in "$keys/key" -pubout) == $(openssl x509 -in "$keys/certificate" -noout -pubkey) ]] ||
    fail "The certificate in ANDROID_KEY belongs to another key."

(($#)) || exit 0
tools=$(printf '%s\n' "$ANDROID_HOME"/build-tools/[0-9]* | sort -V | tail -n 1)
for apk; do
    # Version 4 signatures are separate files, which only serve `adb install`.
    "$tools/apksigner" sign --key "$keys/key" --cert "$keys/certificate" \
        --v4-signing-enabled false "$apk"
    "$tools/apksigner" verify --print-certs "$apk"
done
