#!/usr/bin/env bash
# The project's only build step: compile the app with cargo and put it where Xcode
# expects the executable, with the version from Cargo.toml.
set -euo pipefail
cd "$SRCROOT/.."

# Xcode's own tools must not come before the system's, which cargo uses to compile
# build scripts for the Mac (https://github.com/rust-lang/rust/issues/80817).
export PATH="/usr/bin:/bin:/usr/sbin:/sbin:$HOME/.cargo/bin:$PATH"

case $PLATFORM_NAME in
    iphoneos) target=aarch64-apple-ios ;;
    iphonesimulator) target=aarch64-apple-ios-sim ;;
esac
profile=release
[[ $CONFIGURATION != Debug ]] || profile=dev

cargo build --locked --profile "$profile" --target "$target" -p oxicalc-app
cp "target/$target/${profile/dev/debug}/oxicalc-app" "$TARGET_BUILD_DIR/$EXECUTABLE_PATH"

version=$(cargo pkgid -p oxicalc-app | sed 's/.*[#@]//')
for key in CFBundleShortVersionString CFBundleVersion; do
    /usr/libexec/PlistBuddy -c "Set :$key $version" "$TARGET_BUILD_DIR/$INFOPLIST_PATH"
done
