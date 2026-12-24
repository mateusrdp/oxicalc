# OxiCalc

A native calculator app driven by keyboard and mouse/touch alike, with
the TI-84 series as feature inspiration, written in Rust with
[Slint](https://slint.rs).

**Status:** pre-alpha. v0.1–v0.5 are done: basic, scientific, statistics,
finance and matrix modes, an equation solver and polynomial roots. Graphing
(v0.6) is next. See [ROADMAP.md](ROADMAP.md).

## Using it

Everything works from the keyboard and from the on-screen keypad.

| Keys | Action |
|---|---|
| Enter / Esc | Calculate / clear, or submit / close a panel |
| Up, Down | Earlier and later expressions, or panel rows |
| Left, Right | Move the caret, or change a panel's choice |
| Ctrl+M | Setup: mode, formats, keypad, theme, limits |
| Ctrl+E, Ctrl+P | Equation solver, polynomial roots |
| Ctrl+S, then a letter | Store the last result in a variable |
| Ctrl+L, Ctrl+1, Ctrl+R, Ctrl+D | Statistics: lists, 1-Var, regression, distributions |
| Ctrl+T, Ctrl+I | Finance: TVM, interest |
| Ctrl+G, Ctrl+O | Matrices: edit, operations |

- `ans` is the last result; an operator on an empty line continues from it.
- Parentheses still open at the end close themselves: `sin(30` works.
- Panel fields take expressions, such as `30*12` or `ans/2`.
- `x(x+1)` and `2π` multiply.
- Matrices `[A]`–`[J]` hold up to 10×10 values, typed one row per line. A matrix
  result is kept in `[Ans]`, and `L ÷ R` means `L·R⁻¹`.

## Code layout

- `oxicalc-core`: the expression engine, without dependencies. `tokenizer` →
  `parser` → `eval`, generic over a numeric `domain`.
- `oxicalc-app/src/math`: solver, polynomials, regression, statistics,
  distributions, finance, matrices. Pure functions.
- `oxicalc-app/src/panels`: one `Panel` per feature, each a `form` plus a
  `submit`.
- `oxicalc-app/src/app.rs`: routes input to `model` and `panels`, then updates
  the window. `keypad.rs` lists the keys; `storage.rs` saves the state files,
  whose contents are in `config.rs`, `variables.rs`, `lists.rs` and
  `matrices.rs`.
- `oxicalc-app/ui`: the Slint view.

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
- [docs/RUNBOOK.md](docs/RUNBOOK.md) — build, test, and release operations
- [docs/journal/](docs/journal/) — session journal (read latest at session start)

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
