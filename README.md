# OxiCalc

A native, keyboard-driven calculator app for the desktop, inspired by the
TI-84 series, written in Rust with [Slint](https://slint.rs).

**Status:** pre-alpha — repository scaffold in place; v0.1 (core engine +
Basic mode) is the current milestone. See [ROADMAP.md](ROADMAP.md).

## Building

Prerequisites: Rust stable (≥ 1.95) via [rustup](https://rustup.rs).

```sh
cargo build                     # build the workspace
cargo run -p oxicalc-app        # run the app (Basic-mode UI from v0.1)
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
