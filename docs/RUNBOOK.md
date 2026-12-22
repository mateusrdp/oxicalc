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

## On-screen keypad (v0.4, D-036)

- Every mode shows an on-screen keypad below the input line; all
  operations are dual-input (keyboard shortcut + mouse/touch).
- Layouts (`keypad_layout` in `oxicalc/config.toml`, also menu row 6):
  - **Compact** (default): navigation row (MODE/SOLVER/POLY/scroll),
    a mode function row (Basic `ans` `STO`; Stat `LIST` `1-VAR` `REG`
    `DIST`; Finance `TVM` `INT`), and the TI-style core grid.
  - **Full**: TI-84-style grid (input line + 10 key rows: trig, `π`,
    `nPr`, parentheses, …). It needs more vertical space — the window
    is 420×880 and resizable; on shorter windows use Compact.
- Mode menu (MODE chip in the status line, Row U's MODE key, or
  Ctrl+M): click a row to select, click again to change; numeric rows
  (Max input length, Max expression depth) are edited with an on-screen
  digit pad (`0–9 ⌫ OK`) shown while the menu is open (ruling R4).

## Troubleshooting

- **Window does not open on a minimal Linux install:** install the
  distribution's Wayland/X11 client libraries and `libxkbcommon`.
- **Slint build errors after a version bump:** keep `slint` and `slint-build`
  on the same minor version; they must match.
