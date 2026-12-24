#!/usr/bin/env bash
# Build the Android package for one ABI, unsigned:
#   packaging/apk.sh arm64-v8a|x86_64
#   target/packages/OxiCalc-<version>-<abi>.apk
# Needs $ANDROID_HOME with a platform and build tools of version 36 or newer, the
# NDK r30 in $ANDROID_NDK_ROOT, a JDK (for Slint's own helper) and the Rust target.
set -euo pipefail
cd "$(dirname "$0")/.."

abi=$1
case $abi in
    arm64-v8a) target=aarch64-linux-android ;;
    x86_64) target=x86_64-linux-android ;;
    *) echo "apk.sh: unknown ABI $abi" >&2; exit 1 ;;
esac

manifest=oxicalc-android/AndroidManifest.xml
min_sdk=$(sed -n 's/.*minSdkVersion="\([0-9]*\)".*/\1/p' "$manifest")
target_sdk=$(sed -n 's/.*targetSdkVersion="\([0-9]*\)".*/\1/p' "$manifest")
tools=$(printf '%s\n' "$ANDROID_HOME"/build-tools/[0-9]* | sort -V | tail -n 1)
toolchain=$ANDROID_NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64/bin

version=$(cargo pkgid -p oxicalc-app | sed 's/.*[#@]//')
IFS=. read -r major minor patch <<< "$version"
version_code=$((major * 10000 + minor * 100 + patch))

# Skia's build script looks for the NDK under this name.
export ANDROID_NDK=$ANDROID_NDK_ROOT
export "CC_${target//-/_}=$toolchain/$target$min_sdk-clang"
export "CXX_${target//-/_}=$toolchain/$target$min_sdk-clang++"
export "AR_${target//-/_}=$toolchain/llvm-ar"
linker=CARGO_TARGET_${target//-/_}_LINKER
export "${linker^^}=$toolchain/$target$min_sdk-clang"
cargo build --release --locked --target "$target" -p oxicalc-android

work=target/apk/$abi
rm -rf "$work"
mkdir -p "$work/lib/$abi" "$work/assets" target/packages
cp "target/$target/release/liboxicalc.so" "$work/lib/$abi/"
# Skia is not a crate, so its notice comes with the binary that was downloaded.
packaging/licenses.sh oxicalc-android "$target" > "$work/assets/third-party-licenses"
skia_license=$(find "target/$target" -name LICENSE_SKIA -print -quit)
cat "$skia_license" >> "$work/assets/third-party-licenses"
"$tools/aapt2" compile --dir oxicalc-android/res -o "$work/resources.zip"
"$tools/aapt2" link -o "$work/oxicalc.apk" --manifest "$manifest" -A "$work/assets" \
    -I "$ANDROID_HOME/platforms/android-$target_sdk/android.jar" \
    --version-name "$version" --version-code "$version_code" "$work/resources.zip"
# The library is stored, not compressed, and aligned to the largest page size, so
# that Android maps it from the package instead of unpacking a copy.
(cd "$work" && zip -q -0 -X oxicalc.apk "lib/$abi/liboxicalc.so")
"$tools/zipalign" -f -P 16 4 "$work/oxicalc.apk" "target/packages/OxiCalc-$version-$abi.apk"
