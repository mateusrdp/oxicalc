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
| All gates | `cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test --all` |

## CI

`.github/workflows/ci.yml` runs format, clippy (`-D warnings`), and tests on
pushes to `develop`/`main` and on PRs targeting `develop`/`main`. The `check`
job is a required status check under branch protection on `main`.

## Release (milestone)

1. All gates green on `develop`.
2. PR `develop` → `main`; merge after CI is green.
3. Tag and push: `git tag -a vX.Y.Z -m "vX.Y.Z"` && `git push origin vX.Y.Z`.

## Files

In `<config dir>/oxicalc/` (`~/.config` on Linux): `config.toml`,
`variables.toml`, `lists.toml`, `matrices.toml` (rows of numbers under `a`–`j`
and `ans`, up to 10×10) and `graph.toml` (up to ten `[[functions]]` with
`expression` and `enabled`, the `[window]` as `x` and `y` ranges, and the
`[table]` with `start` and `step`). A damaged file is reported on stderr and
replaced by defaults the next time that state changes, so copy it first if it
matters. Deleting a file resets it.

`keypad_layout` is `Compact` (default) or `Full`, which adds every function key.
`theme` is `system`, `dark` or `light`.

## Troubleshooting

- **Plots feel slow:** `SLINT_BACKEND=winit-software` or `winit-femtovg` picks the
  renderer. Without a GPU the software one can be the faster of the two.
- **Window does not open on a minimal Linux install:** install the
  distribution's Wayland/X11 client libraries and `libxkbcommon`.
- **Slint build errors after a version bump:** keep `slint` and `slint-build`
  on the same minor version; they must match.
