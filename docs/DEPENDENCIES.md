# Dependency policy

1. **Std first.** The Rust standard library before any crate.
2. **Few dependencies.** Every dependency must be justified here and in
   `docs/DECISIONS.md`.
3. **`oxicalc-core` stays pure.** No UI or platform dependencies in core;
   any core dependency needs special justification.
4. **License review.** Only permissive or GPL-compatible licenses.
5. **One UI stack.** Slint is the only UI framework; do not add a second.

## Current inventory (updated 2026-12-24)

| Crate | Version | Used by | Purpose | License |
|---|---|---|---|---|
| `slint` | 1.19.1 | oxicalc-app | Declarative UI toolkit | GPL-3.0-only OR royalty-free |
| `slint-build` | 1.19.1 | oxicalc-app (build) | Compiles `.slint` at build time | GPL-3.0-only OR royalty-free |
| `serde` (+ `derive`) | 1.0.230 | oxicalc-app | Config (de)serialization (D-009) | MIT OR Apache-2.0 |
| `toml` | 1.2.3 | oxicalc-app | Config file format (D-009) | MIT OR Apache-2.0 |
| `statrs` | 0.18.0 | oxicalc-app | Statistical distributions, normal PDF, binomial, Poisson, t (D-025) | MIT |
| `libm` | 0.2 | oxicalc-app | `erfc` for the normal CDF (D-044); already pulled in by Slint | MIT |
| `nalgebra` | 0.35 (`std` only) | oxicalc-app | Matrix storage and LU factorization (D-037, D-047) | Apache-2.0 |
| `i-slint-backend-testing` | =1.19.1 (exact pin) | oxicalc-app (dev) | Headless UI contract tests (D-023) | GPL-3.0-only OR royalty-free |

The testing backend is an internal slint crate: it follows no semver and
its version must exactly match the slint version (its README), hence `=`.
Dev-dependency only — it is not linked into the shipped binary.

`oxicalc-core`: **no dependencies** by design (D-007, D-008).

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
