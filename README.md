# OxiCalc

A native calculator app driven by keyboard and mouse/touch alike, with
the TI-84 series as feature inspiration, written in Rust with
[Slint](https://slint.rs).

**Status:** pre-alpha. v0.1–v0.7 are done: basic, scientific, statistics,
finance, matrix and graph modes, an equation solver, polynomial roots, and
packages for Linux. Mobile (v0.8) is next. See [ROADMAP.md](ROADMAP.md).

## Installing

For Linux on x86-64, from <https://mateusrdp.github.io/oxicalc>: an apt repository
(Debian 12, Ubuntu 22.04 and newer), a dnf repository (Fedora) and a Flatpak.
An AppImage is attached to each
[release](https://github.com/mateusrdp/oxicalc/releases). The commands are on that
page and in [docs/PACKAGING.md](docs/PACKAGING.md#installing).

## Using it

Everything works from the keyboard and from the on-screen keypad.

| Keys | Action |
|---|---|
| Enter / Esc | Calculate / clear, or submit / close a panel |
| Up, Down | Earlier and later expressions, or panel rows |
| Left, Right | Move the caret, or change a panel's choice |
| Ctrl+M | Setup: mode, formats, keypad, theme, limits |
| Ctrl+E, Ctrl+P | Equation solver, polynomial roots |
| Ctrl+K | Constants: type to search, Enter to insert |
| Ctrl+H | Fold the keypad away, or bring it back |
| Page Up, Page Down | Scroll the history |
| Ctrl+S, then a letter | Store the last result in a variable |
| Ctrl+L, Ctrl+1, Ctrl+R, Ctrl+D | Statistics: lists, 1-Var, regression, distributions |
| Ctrl+T, Ctrl+I | Finance: TVM, interest |
| Ctrl+G, Ctrl+O | Matrices: edit, operations |
| Ctrl+Y, Ctrl+W, Ctrl+B, Ctrl+T | Graph: functions, window, table setup, table |
| T, +, −, 0, S | Graph: trace, zoom in, zoom out, reset, standard window |
| Arrows | Graph: pan, move the trace cursor, or scroll the table |

- `ans` is the last result; an operator on an empty line continues from it.
- Parentheses still open at the end close themselves: `sin(30` works.
- Constants are written in braces, such as `2{c}` or `{h}{c}/{kB}`; upper and lower
  case differ. Finance mode lists day counts, payment periods, bond and risk
  constants. Every other mode lists mathematics, physics and engineering.
- Drag the line above the keypad to resize the display; all the way down folds the
  keypad away.
- Panel fields take expressions, such as `30*12` or `ans/2`.
- `x(x+1)` and `2π` multiply.
- Matrices `[A]`–`[J]` hold up to 10×10 values, typed one row per line. A matrix
  result is kept in `[Ans]`, and `L ÷ R` means `L·R⁻¹`.

- Graphs `Y1`–`Y10` are functions of `x` and may use stored variables. Drag to
  pan, turn the wheel to zoom, tap a curve to trace it. RESET returns to the
  window set last.

## Code layout

- `oxicalc-core`: the expression engine, without dependencies. `tokenizer` →
  `parser` → `eval`, generic over a numeric `domain`.
- `oxicalc-app/src/math`: solver, polynomials, regression, statistics,
  distributions, finance, matrices, and for graphs the window's scaling and the
  curves' sampling. Pure functions.
- `oxicalc-app/src/panels`: one `Panel` per feature, each a `form` plus a
  `submit`.
- `oxicalc-app/src/app.rs`: routes input to `model` and `panels`, then updates
  the window. `plot.rs` holds what graph mode shows; the view asks it for the
  lines when it draws. `keypad.rs` lists the keys and
  `constants.rs` the constants; `storage.rs` saves the state files,
  whose contents are in `config.rs`, `variables.rs`, `lists.rs`, `matrices.rs`
  and `graph.rs`.
- `oxicalc-app/ui`: the Slint view.
- `packaging`: desktop metadata, one script per package format, the script that
  signs and lays out the repositories, and the tests that install them.

## Building

Prerequisites: Rust stable (≥ 1.95) via [rustup](https://rustup.rs).

```sh
cargo build                     # build the workspace
cargo run --release             # run the app
cargo test --all                # run all tests
cargo fmt --all --check         # formatting gate
cargo clippy --all-targets -- -D warnings   # lint gate
```

See [docs/RUNBOOK.md](docs/RUNBOOK.md) for full operations.

## Documentation

- [ROADMAP.md](ROADMAP.md) — milestones, scope, and out-of-scope lists
- [AGENTS.md](AGENTS.md) — contribution and coding-agent conventions
- [docs/DECISIONS.md](docs/DECISIONS.md) — decision registry
- [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md) — dependency policy and inventory
- [docs/PACKAGING.md](docs/PACKAGING.md) — packages, repositories, signing key, releases
- [docs/RUNBOOK.md](docs/RUNBOOK.md) — build, test, and release operations
- [docs/journal/](docs/journal/) — session journal (read latest at session start)

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-whitebg.png)](https://slint.dev)

