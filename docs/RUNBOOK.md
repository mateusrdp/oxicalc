# Runbook

## Prerequisites

- Rust stable via [rustup](https://rustup.rs) (≥ 1.95 — Slint MSRV).
  CI uses stable.
- Linux build: fontconfig development files must be present
  (`libfontconfig-dev` on Debian/Ubuntu, `fontconfig-devel` on Fedora);
  Slint's font stack needs them at build time.
- Linux runtime: Wayland/X11 client libraries and `libxkbcommon` must be
  present to open a window (standard on desktop distros).

## Daily commands

| Task | Command |
|---|---|
| Build | `cargo build --workspace` |
| Run | `cargo run -p oxicalc-app` |
| Test | `cargo test --all` |
| Format | `cargo fmt --all` |
| Lint | `cargo clippy --all-targets -- -D warnings` |
| Speed of the engine | `cargo bench -p oxicalc-core` |
| Slowest matrices | `cargo test --release -p oxicalc-app slowest -- --ignored --nocapture` |
| Pictures of the manual | `OXICALC_SCREENSHOTS=1 cargo test -p oxicalc-app manual` |
| All gates | `cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test --all` |

## CI

`.github/workflows/ci.yml` runs format, clippy (`-D warnings`), and tests on
pushes to `develop`/`main` and on PRs targeting `develop`/`main`. The `check`
job is a required status check under branch protection on `main`.

`.github/workflows/packages.yml` builds all packages and installs, starts and
removes them in clean containers. It runs on PRs that touch `packaging/`, its
workflows or the Cargo manifests, and takes about 15 minutes.

`.github/workflows/mobile.yml` builds the Android package, starts it in an emulator,
and builds and tests the iOS app in two simulators. It runs on PRs that touch the app,
the core, `oxicalc-android`, `ios` or its scripts, not on documentation. Screenshots
are attached to the run.

## Android

Building and testing: [PACKAGING.md](PACKAGING.md#building-and-testing-locally). To run
the app on a connected phone, build and sign it as described there, then
`adb install -r target/packages/*-arm64-v8a.apk`. Messages: `adb logcat -s
RustStdoutStderr`.

## iOS

Needs a Mac with Xcode 16 or newer, Rust from rustup, and
`rustup target add aarch64-apple-ios aarch64-apple-ios-sim`.

- **Simulator:** open `ios/OxiCalc.xcodeproj`, choose one and press Run.
- **Your own device:** the same, after choosing your team under Signing &
  Capabilities and, if Xcode says that the name is taken, another bundle identifier. A
  free Apple ID is enough, but the app then stops starting after seven days until you
  install it again.
- **App Store:** not planned. It needs a paid Apple developer account.

## Release (milestone)

1. All gates green on `develop`, with the new version in `Cargo.toml`.
2. PR `develop` → `main`; merge after CI is green.
3. Run the "Release" workflow on `main`. It creates the tag; do not push one.

Setup, signing key and what to do when it fails: [PACKAGING.md](PACKAGING.md).

## Files

In `<config dir>/oxicalc/` (`~/.config` on Linux, `Library/Application Support` in the
app's container on iOS), and in the app's private directory on Android: `config.toml`,
`variables.toml` (numbers, or exact and complex ones as text such as `"2/3"`, `"√2/2"`,
`"5π/6"` or `"3+4i"`), `lists.toml`, `matrices.toml` (rows of the same under `a`–`j` and `ans`, up to
10×10; `1` is exact and `1.0` a float) and `graph.toml` (up to ten `[[functions]]` with
`expression` and `enabled`, the `[window]` as `x` and `y` ranges, and the
`[table]` with `start` and `step`). A damaged file is reported on stderr and
replaced by defaults the next time that state changes, so copy it first if it
matters. Deleting a file resets it.

`keypad_layout` is `Compact` (default) or `Full`, which adds every function key.
`theme` is `system`, `dark` or `light`. `complex_results` is `off` (default),
`rectangular` or `polar`.

## Troubleshooting

- **Variables or matrices are gone after going back to an older version:** v0.8 reads
  no quoted values in `variables.toml`, v0.9 none with `√`, v0.10 none with `i`, and the
  first two none in `matrices.toml`. Replace the quoted ones by decimals before saving anything there, or
  keep the new version.

- **A symbol shows as an empty box on Android:** its fonts lack the character. Draw it in
  `symbols.slint`.
- **The Android app crashes at the start with a missing `__ndk1` symbol:** it was linked
  with an NDK older than r30.

- **Plots feel slow:** `SLINT_BACKEND=winit-software` or `winit-femtovg` picks the
  renderer. Without a GPU the software one can be the faster of the two.
- **Window does not open on a minimal Linux install:** the `.deb`, `.rpm` and
  Flatpak bring what they need. For the AppImage and own builds, install the
  distribution's Wayland/X11 client libraries, `libxkbcommon` and OpenGL.
- **Wrong or missing icon in the task bar:** the desktop file, the icon and
  `APP_ID` in `lib.rs` must have the same name.
- **Slint build errors after a version bump:** keep `slint` and `slint-build`
  on the same minor version; they must match.
