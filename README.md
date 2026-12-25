# OxiCalc

A native calculator app driven by keyboard and mouse/touch alike, with
the TI-84 series as feature inspiration, written in Rust with
[Slint](https://slint.rs).

**Status:** pre-alpha. v0.1–v0.10 are done: basic, scientific and finance modes,
packages for Linux, mobile apps, and exact arithmetic. Before 1.0 it has to be tried on
real phones. See [ROADMAP.md](ROADMAP.md).

## Installing

| System | How | Updates itself |
|---|---|---|
| Android 8 or newer, 64-bit ARM | [Obtainium](#android) | yes |
| Debian 12, Ubuntu 22.04 or newer | [apt repository](#debian-and-ubuntu) | with the system |
| Fedora | [dnf repository](#fedora) | with the system |
| Any Linux with Flatpak | [Flatpak](#flatpak) | with Flatpak |
| Any other Linux | [AppImage](#appimage) | no |
| iPhone, iPad | [build it with Xcode](#iphone-and-ipad) | no |
| Windows, macOS | [build it with cargo](#building); untested | no |

The Linux packages are for x86-64. Everything is also on the
[releases page](https://github.com/mateusrdp/oxicalc/releases).

### Android

With [Obtainium](https://obtainium.imranr.dev), which installs apps from where they
are released and keeps them up to date:

1. Install Obtainium from [its releases](https://github.com/ImranR98/Obtainium/releases).
2. In Obtainium, open **Add App**, enter `https://github.com/mateusrdp/oxicalc` as the
   source and tap **Add**.
3. Tap **Install**. Android asks once whether Obtainium may install apps.

Without it, download `OxiCalc-<version>-arm64-v8a.apk` from the
[latest release](https://github.com/mateusrdp/oxicalc/releases/latest) and open it.
OxiCalc is not on F-Droid or Google Play.

### Debian and Ubuntu

```sh
sudo wget -O /etc/apt/sources.list.d/oxicalc.sources https://mateusrdp.github.io/oxicalc/oxicalc.sources
sudo apt update
sudo apt install oxicalc
```

### Fedora

```sh
sudo curl -o /etc/yum.repos.d/oxicalc.repo https://mateusrdp.github.io/oxicalc/oxicalc.repo
sudo dnf install oxicalc
```

### Flatpak

```sh
flatpak install https://mateusrdp.github.io/oxicalc/oxicalc.flatpakref
```

### AppImage

Download it from the [latest release](https://github.com/mateusrdp/oxicalc/releases/latest), then:

```sh
chmod +x OxiCalc-*.AppImage && ./OxiCalc-*.AppImage
```

### iPhone and iPad

There is no download: Apple only lets apps be installed that were signed with a
developer account, and OxiCalc has none. With a Mac you can install it on your own
device; see [docs/RUNBOOK.md](docs/RUNBOOK.md#ios).

## Using it

- **Basic** (the default): everyday arithmetic, percent, powers, roots, factorial
  and a memory.
- **Scientific**: functions, exact fractions, square roots and multiples of π, number formats, all
  constants, equation solver, roots and factors of polynomials, statistics, exact
  matrices and graphs.
- **Finance**: time value of money, amortization, interest, NPV and IRR,
  depreciation, margins, markups and tax, with finance constants.

Everything works from the keyboard and from the on-screen keypad. The keypad uses
symbols; on a computer, rest the pointer on a key to see its name.

| Symbol | Name | Symbol | Name |
|---|---|---|---|
| ± ƒ $ | Basic, scientific, finance mode | ☰ (sliders) | Setup |
| √ σ [ ] ∿ | Calculator, statistics, matrices, graph | 360° / 2π | Degrees / radians |
| 0.5 / ½ | Decimals / fractions | 1000, 10ⁿ, 10³ⁿ | Normal, scientific, engineering |
| ▶x, x▶ | Store in, recall a variable | x=?, xⁿ | Equation solver, polynomials |
| a/b | Exact or decimal results | | |
| {}, Σ, line, bell | Lists, 1-Var, regression, distributions | [ ], A×B | Edit matrices, operations |
| clock, bars, i% | TVM, amortization, interest | NPV, $▼, $+% | NPV and IRR, depreciation, pricing |
| Y=, frame, Δx, table | Functions, window, table setup, table | crosshair, 1:1, ±10 | Trace, reset, standard window |

| Keys | Action |
|---|---|
| Enter / Esc | Calculate / clear, or submit / close a panel |
| Up, Down | Earlier and later expressions, or panel rows |
| Left, Right | Move the caret, or change a panel's choice |
| Ctrl+M | Setup: mode, formats, keypad, theme, limits |
| Ctrl+K | Constants: type to search, Enter to insert (not in basic mode) |
| Ctrl+H | Fold the keypad away, or bring it back |
| Page Up, Page Down | Scroll the history |
| Ctrl++, Ctrl+−, Ctrl+0 | Basic, finance: add to memory, subtract, clear. Type `m` to recall |
| Ctrl+E, Ctrl+P | Scientific: equation solver, polynomials |
| Ctrl+F | Scientific: exact or decimal results |
| Ctrl+S, then a letter | Scientific: store the last result in a variable |
| Ctrl+L, Ctrl+1, Ctrl+R, Ctrl+D | Scientific: lists, 1-Var, regression, distributions |
| Ctrl+G, Ctrl+O | Scientific: edit matrices, matrix operations |
| Ctrl+Y, Ctrl+W, Ctrl+B, Ctrl+T | Graph: functions, window, table setup, table |
| Ctrl+T, Ctrl+L, Ctrl+I | Finance: TVM, amortization, interest |
| Ctrl+N, Ctrl+D, Ctrl+P | Finance: NPV and IRR, depreciation, pricing and tax |
| T, +, −, 0, S | Graph: trace, zoom in, zoom out, reset, standard window |
| Arrows | Graph: pan, move the trace cursor, or scroll the table |

- `ans` is the last result; an operator on an empty line continues from it.
- Parentheses still open at the end close themselves: `sin(30` works.
- Results are computed exactly where possible: `1/3*3` is 1, `sqrt(2)^2` is 2 and
  `sin(π/6)` is 1/2. With the a/b key they are shown that way, as `5/6`, `(1+√5)/2` or
  `2π/3`; a decimal is then a rounded result. Fractions have up to about 3000 digits.
- Sums of square roots are exact up to four terms, as in `1/(√2+√3)`. `√2` can be typed
  like `sqrt(2)`; `√` applies to the number, name or bracket after it.
- Polynomials with fractions as coefficients are factored up to degree 40. Their real
  roots are written with radicals where possible: `1, -1, -1` gives (1±√5)/2.
- Constants are written in braces, such as `2{c}` or `{h}{c}/{kB}`; upper and lower
  case differ. Finance mode lists day counts, payment periods, bond and risk
  constants, scientific mode mathematics, physics and engineering.
- Drag the line above the keypad to resize the display; all the way down folds the
  keypad away.
- Panel fields take expressions, such as `30*12` or `ans/2`.
- `x(x+1)` and `2π` multiply.
- Matrices `[A]`–`[J]` hold up to 10×10 values, typed one row per line. A matrix
  result is kept in `[Ans]`, and `L ÷ R` means `L·R⁻¹`. Results are exact if all entries
  are; `≈` marks an exact one too long for the table, which the editor shows in full.

- Graphs `Y1`–`Y10` are functions of `x` and may use stored variables. Drag to
  pan, turn the wheel or pinch to zoom, tap a curve to trace it. RESET returns to the
  window set last.
- On a phone, turn it on its side to have the keypad next to the display.

## Code layout

- `oxicalc-core`: the expression engine, without dependencies. `tokenizer` →
  `parser` → `eval`, generic over a numeric `domain`: floats, or in `exact` fractions of
  any size, square roots and multiples of π.
- `oxicalc-app/src/math`: solver, polynomials with their factors and radicals,
  regression, statistics, distributions, finance, matrices (`matrix/exact` and
  `matrix/float`), and for graphs the window's scaling and the curves' sampling. Pure
  functions.
- `oxicalc-app/src/panels`: one `Panel` per feature, each a `form` plus a
  `submit`.
- `oxicalc-app/src/app.rs`: routes input to `model` and `panels`, then updates
  the window. `plot.rs` holds what graph mode shows; the view asks it for the
  lines when it draws. `keypad.rs` lists the keys and
  `constants.rs` the constants; `storage.rs` saves the state files,
  whose contents are in `config.rs`, `variables.rs`, `lists.rs`, `matrices.rs`
  and `graph.rs`.
- `oxicalc-app/ui`: the Slint view.
- `oxicalc-android`: Android's entry point, manifest and icon. `ios`: the Xcode
  project, which runs cargo, and its UI test.
- `packaging`: desktop metadata, one script per package format, the scripts that
  sign and lay out the repositories, and the tests that install them.
- `fastlane`: descriptions and images for Android app stores.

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
- [docs/PACKAGING.md](docs/PACKAGING.md) — packages, repositories, signing keys, releases
- [docs/RUNBOOK.md](docs/RUNBOOK.md) — build, test, and release operations
- [docs/journal/](docs/journal/) — session journal (read latest at session start)

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-whitebg.png)](https://slint.dev)

