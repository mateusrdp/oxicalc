# Dependency policy

1. **Std first.** The Rust standard library before any crate.
2. **Few dependencies.** Every dependency must be justified here and in
   `docs/DECISIONS.md`.
3. **`oxicalc-core` stays pure.** No UI or platform dependencies in core;
   any core dependency needs special justification.
4. **License review.** Only permissive or GPL-compatible licenses.
5. **One UI stack.** Slint is the only UI framework; do not add a second.

## Current inventory (updated 2026-12-25)

| Crate | Version | Used by | Purpose | License |
|---|---|---|---|---|
| `slint` | 1.19.1 | oxicalc-app | Declarative UI toolkit | GPL-3.0-only OR royalty-free |
| `slint-build` | 1.19.1 | oxicalc-app (build) | Compiles `.slint` at build time | GPL-3.0-only OR royalty-free |
| `serde` (+ `derive`) | 1.0.230 | oxicalc-app | Config (de)serialization (D-009) | MIT OR Apache-2.0 |
| `toml` | 1.2.3 | oxicalc-app | Config file format (D-009) | MIT OR Apache-2.0 |
| `statrs` | 0.18.0 | oxicalc-app | Statistical distributions, normal PDF, binomial, Poisson, t (D-025) | MIT |
| `libm` | 0.2 | oxicalc-app | `erfc` for the normal CDF (D-044); already pulled in by Slint | MIT |
| `nalgebra` | 0.35 (`std` only) | oxicalc-app | Matrix storage; LU factorization of float matrices (D-037, D-047, D-075); its complex floats for the roots of polynomials (D-085) | Apache-2.0 |
| `webbrowser` | 1.2 | oxicalc-app | Opens the manual (D-078); already pulled in by Slint, except on Android | MIT OR Apache-2.0 |
| `i-slint-backend-testing` | =1.19.1 (exact pin) | oxicalc-app (dev) | Headless UI tests (D-023) and the manual's pictures (D-079) | GPL-3.0-only OR royalty-free |
| `i-slint-core` | =1.19.1 (exact pin) | oxicalc-app (dev) | Names the touch phases, to play fingers in UI tests; already pulled in by Slint | GPL-3.0-only OR royalty-free |
| `png` | 0.18 | oxicalc-app (dev) | Writes the manual's pictures (D-079); already pulled in by Slint | MIT OR Apache-2.0 |

The `i-slint` crates are internal: they follow no semver and
their version must exactly match the slint version, hence `=`.
Only the tests use them.

On Android, `slint` is used with the feature `backend-android-activity-06` (D-060). It
brings `android-activity`, `jni`, `ndk` (all MIT OR Apache-2.0) and Skia (BSD-3-Clause).
iOS brings Skia as well. `skia-bindings` downloads Skia ready-built from its GitHub
releases during the build.

`oxicalc-core`: **no dependencies** by design (D-007, D-008). `num-rational`,
`num-bigint` and `rug` were considered for exact numbers and rejected (D-066).
Square roots and exact matrices (v0.10) are our own code as well and added nothing.

Transitive dependencies are accepted as-is from Slint and serde/toml; they
are reviewed only when a dependency is added or updated.

## Build and release tools (D-053, D-054)

Not part of the program. Actions are pinned to a commit, the build container and
the AppImage runtime to a hash.

| Tool or action | Used for | Why this one |
|---|---|---|
| `actions/checkout`, `upload-artifact`, `download-artifact` | Moving files between jobs | GitHub's own; no alternative without a third party |
| `actions/upload-pages-artifact`, `deploy-pages` | Publishing the site | GitHub's own; publishes without a branch of binaries |
| `Swatinem/rust-cache` | Compiled dependencies | Already used by CI |
| `dtolnay/rust-toolchain` | Rust for CI | Already used by CI |
| `rust:1.100-bookworm` image | Building the release binary | Official; Debian 12 keeps the binary usable on older systems |
| `dpkg-deb`, `apt-ftparchive` | `.deb`, apt index | Debian's own tools |
| `rpmbuild`, `rpmsign`, `createrepo_c` | `.rpm`, dnf index | Fedora's own tools |
| `flatpak`, `ostree`, `appstreamcli` | Flatpak bundle and repository | The format has no others |
| AppImage `type2-runtime` 20251108 | First part of the AppImage | Official; needs no libfuse2 on the user's system |
| `mksquashfs`, `rsvg-convert` | AppImage contents and its icon | In Ubuntu's archive |
| `desktop-file-validate`, `shellcheck` | Checking metadata and scripts | In Ubuntu's archive or on the runner |
| `Xvfb`, `xev`, `xwininfo` | Starting the packaged app in tests | `xev` reports the window as an event, so tests do not poll |

For mobile (D-061, D-062), nothing is installed that the GitHub runners do not have,
except the emulator's system image. No action was added.

| Tool | Used for | Why this one |
|---|---|---|
| Android NDK r30 | Linking the library | Required by Slint's Skia binaries |
| `aapt2`, `zipalign`, `apksigner` | Packing and signing the APK | The SDK's own tools, which Gradle calls too |
| Android emulator, `adb` | Testing the APK | Google's own; a third-party action would only wrap these commands |
| `xcodebuild`, `simctl`, XCUITest | Building and testing for iOS | Apple's own; there are no others |
| `openssl` | Making and converting the Android key | On every system; no Java keystore or passwords |
