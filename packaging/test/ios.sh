#!/usr/bin/env bash
# Build the Xcode project for the simulator and use the app's keypad on a small and
# a large screen, upright and on its side. Needs a Mac with Xcode 16 or newer.
#   target/screenshots/ios-*
set -euo pipefail
cd "$(dirname "$0")/../../ios"
screenshots=$PWD/../target/screenshots
# Outside of target, which CI keeps between runs.
work=$(mktemp -d)
mkdir -p "$screenshots"

xcode() {
    xcodebuild "$@" -quiet -project OxiCalc.xcodeproj -scheme OxiCalc -derivedDataPath "$work/build"
}

xcode build-for-testing -destination 'generic/platform=iOS Simulator'
while IFS=: read -r size model; do
    device=$(xcrun simctl create "oxicalc-$size" "$model")
    status=0
    xcode test-without-building -destination "id=$device" -resultBundlePath "$work/$size.xcresult" || status=$?
    # Also after a failure, which has a screenshot of its own.
    xcrun xcresulttool export attachments --path "$work/$size.xcresult" --output-path "$screenshots/ios-$size"
    xcrun xcresulttool get test-results metrics --path "$work/$size.xcresult"
    # What the test saw, to understand a failure from the log alone.
    ((status == 0)) || find "$screenshots/ios-$size" -name '*.txt' -exec cat {} +
    xcrun simctl delete "$device"
    ((status == 0)) || exit "$status"
done << 'END'
small:iPhone SE (3rd generation)
large:iPad Pro 13-inch (M5)
END
