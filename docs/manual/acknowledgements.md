# Acknowledgements

OxiCalc stands on the work of many people who gave theirs away. Thank you.

## Libraries in the app

| Project | By | What it does for OxiCalc | Licence |
|---|---|---|---|
| [Slint](https://slint.dev) | SixtyFPS GmbH and contributors | The whole interface: window, drawing, text and input on every platform | GPL-3.0-only, royalty-free or commercial; OxiCalc uses the royalty-free one |
| [nalgebra](https://nalgebra.org) | Sébastien Crozet, Dimforge and contributors | Matrices and their factorization | Apache-2.0 |
| [statrs](https://github.com/statrs-dev/statrs) | Michael Ma and the statrs developers | Probability distributions | MIT |
| [libm](https://github.com/rust-lang/compiler-builtins) | Alex Crichton, Amanieu d'Antras, Jorge Aparicio, Trevor Gross and the Rust project, from musl's mathematics library | The error function behind the normal distribution | MIT |
| [serde](https://serde.rs) | Erick Tryzelaar, David Tolnay and contributors | Turning state into files and back | MIT or Apache-2.0 |
| [toml](https://github.com/toml-rs/toml) | Alex Crichton, Ed Page and contributors | The format of these files | MIT or Apache-2.0 |
| [webbrowser](https://github.com/amodm/webbrowser-rs) | Amod Malviya and contributors | Opening this manual | MIT or Apache-2.0 |

These bring further libraries along, several hundred in all. Among those that Slint relies on are [winit](https://github.com/rust-windowing/winit) for windows, [FemtoVG](https://github.com/femtovg/femtovg) for drawing on the desktop and [Skia](https://skia.org) by Google for drawing on Android
and iOS. The complete list, with the licence texts, is installed with every Linux package and included in the Android app.

## Tools

- The [Rust](https://www.rust-lang.org) language, its compiler and cargo.
- [png](https://github.com/image-rs/image-png) by the image-rs developers, which writes the pictures of this manual.
- The packaging tools of Debian and Fedora, [Flatpak](https://flatpak.org) and [AppImage](https://appimage.org).
- [Obtainium](https://obtainium.imranr.dev) by Imran Remtulla, which keeps the Android app up to date.
- The programs that results were checked against: [SymPy](https://www.sympy.org), [mpmath](https://mpmath.org), [num-bigint](https://github.com/rust-num/num-bigint) and [Wolfram MathWorld](https://mathworld.wolfram.com).

## Books and data

- Donald Knuth, *The Art of Computer Programming*, volume 2: long division, greatest common divisors, polynomials.
- Joachim von zur Gathen and Jürgen Gerhard, *Modern Computer Algebra*: factoring.
- [CODATA 2022](https://physics.nist.gov/cuu/Constants/), published by NIST: physical constants.
- Jay Devore, *Probability and Statistics for Engineering and the Sciences*, and the [NIST/SEMATECH e-Handbook](https://www.itl.nist.gov/div898/handbook/): tables for the tests.
- Texas Instruments' guidebooks to the TI-84 Plus, a model of what a calculator should explain.

## Pictures

The photo of the TI-84 Plus in the [introduction](introduction.md) is by [Kevauto](https://commons.wikimedia.org/wiki/File:TI-84_Plus_front.jpg), under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), reduced in size. That licence applies to the photo only.

## Trademarks

TI-84 Plus is a product of Texas Instruments. OxiCalc is an independent project, neither made nor endorsed by Texas Instruments.
