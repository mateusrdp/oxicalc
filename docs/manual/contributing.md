# Contributing

Bug reports, ideas and code are welcome in the [issues](https://github.com/mateusrdp/oxicalc/issues). A wrong result is the most valuable report: please give the calculation, what you got, and what is right.

## Building

You need Rust 1.95 or newer from [rustup](https://rustup.rs). On Linux also the development files of fontconfig: `libfontconfig-dev` on Debian and Ubuntu, `fontconfig-devel` on Fedora.

```sh
cargo run -p oxicalc-app            # run it
cargo run --release -p oxicalc-app  # with full speed; takes minutes to build
```

Android and iOS are described in the [runbook](../RUNBOOK.md).

## Before a pull request

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all
```

All three have to pass; CI runs them too. Branch from `develop` and open the pull request against `develop`. `main` holds releases only. Subjects of commits follow the form `feat(ui): …`, `fix(core): …`, `docs: …`.

## Tests

| Where | What it checks |
|---|---|
| `oxicalc-core/tests/golden.rs` | Expressions with results from published tables, the TI-84 or Wolfram, with the source noted |
| `oxicalc-core/tests/exact.rs` | Exact arithmetic |
| Next to each module | Its own functions |
| `oxicalc-app/src/ui_tests.rs` | The real window without a screen: clicks by a control's name, and key presses |
| `oxicalc-app/src/ui_tests/manual.rs` | Every example of this manual |
| `packaging/test` | The packages, installed in clean containers, an emulator and a simulator |

**Results need a source.** "Looks right" is not enough: compare with a published value or an independent program.

**Benefits of testing the window without a screen.** It runs anywhere in seconds and notices a key that does the wrong thing. **Limitations.** It depends on an internal crate of Slint that has to match its version exactly, and it does not notice if something looks ugly.

## This manual

The examples are tests. If you change an example, change it in `ui_tests/manual.rs` as well. To draw the pictures again:

```sh
OXICALC_SCREENSHOTS=1 cargo test -p oxicalc-app manual
```

They are written to `docs/manual/images`. The fonts of your system are used, so commit only the pictures that you meant to change.

## Speed

```sh
cargo bench -p oxicalc-core
```

Priorities are performance, portability and polish, in this order. If you change the engine, run the benchmark before and after, several times in turns, and compare the best runs.

## Decisions and dependencies

Write down a decision that others will ask about in [DECISIONS.md](../DECISIONS.md), with the alternatives and why they lost. Add a new dependency to [DEPENDENCIES.md](../DEPENDENCIES.md) as well. Its licence has to be compatible with the GPL, version 3 or later.

## Packages and releases

Every package is made from one binary, built on Debian 12 so that it runs on systems from 2022 on.

| Format | Made with | Updates |
|---|---|---|
| `.deb`, `.rpm` | The distributions' own tools | From signed repositories on GitHub Pages |
| Flatpak | `flatpak`, without the builder | From a repository on GitHub Pages |
| AppImage | `mksquashfs` and the official runtime | None |
| Android | The SDK's own tools, without Gradle | Through Obtainium |

The Release workflow is started by hand on `main`. It builds, tests, signs, publishes and creates the tag. [PACKAGING.md](../PACKAGING.md) has the details, including the keys.

## Licence

OxiCalc is under the GPL, version 3 or later. By contributing, you agree to publish your work under it.
