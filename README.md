# OxiCalc

OxiCalc is a calculator for Linux, Android, iOS, Windows and macOS. It does everyday sums, and it
also does what usually needs a graphing calculator: functions, exact fractions and roots, equations,
statistics, matrices, graphs and finance. It is free software, works offline, and is written in
[Rust](https://www.rust-lang.org) with a [Slint](https://slint.dev) interface.

It has three modes, so that you only see what you need:

- **Basic**: arithmetic, percent, powers, roots and a memory.
- **Scientific**: functions, exact results, complex numbers, more than a hundred physical constants, an equation
  solver, polynomials, derivatives, integrals, statistics, matrices, and graphs in 2D and 3D.
- **Finance**: loans and savings, amortization, interest, investments, depreciation, margins and tax.

## Where the idea comes from

<img align="right" width="190" src="docs/manual/images/ti-84-plus.jpg" alt="A TI-84 Plus: a black and silver graphing calculator with a grey-green screen and about fifty keys">

OxiCalc's set of features is inspired by the **TI-84 Plus**, the graphing calculator that a generation
of students learned with.

Texas Instruments made its first graphing calculator, the TI-81, in
[1990](https://education.ti.com/en/about/timeline.html). The TI-83 of 1996 added statistics and
finance, and the TI-83 Plus of 1999 added memory that could take new applications. The **TI-84 Plus**
followed in [June 2004](https://education.ti.com/en/customer-support/knowledge-base/ti-83-84-plus-family/general-information/12662)
with the same keys and menus, a faster processor and a USB port. By today's standards it is tiny: a
15 MHz Zilog Z80, 24 KB of memory for the user and a
[screen of 96×64 dots](https://en.wikipedia.org/wiki/TI-84_Plus_series). A colour screen came in 2013,
the slimmer TI-84 Plus CE in 2015, and Python in 2021. The family is still made and still taught.

Several things made it last:

- **Schools settled on it.** TI invested in
  [training for teachers and in textbook supplements](https://www.edweek.org/technology/four-decades-of-domination/2008/01)
  that show its key presses step by step. In the year to June 2014, TI had
  [93 % of graphing calculator sales in the United States](https://www.mentalfloss.com/article/73831/why-are-graphing-calculators-so-expensive),
  as The Washington Post reported.
- **Exams allow it.** It is
  [approved for the SAT, the ACT, AP and IB tests](https://education.ti.com/84-info), where a phone
  is not.
- **It stayed the same.** What you learned on a TI-83 in 1996 still works, and so do most programs.
- **It covers a whole course.** One device takes you from fractions to calculus, statistics and
  compound interest.

It also has limits. Results have about ten visible digits, the screen is small, many functions sit
behind a second key or three menus deep, and critics have long pointed out that its price
[hardly fell](https://thehustle.co/graphing-calculators-expensive) while everything else in electronics
got cheaper.

OxiCalc takes the breadth of the TI-84 and rethinks the rest. It does not imitate the keypad or the
menus, and where the original rounds, OxiCalc prefers the most precise answer. It is not an emulator
and does not run TI programs.

<br clear="right">

## Who it is for

- **Students and teachers** of mathematics, physics, chemistry, statistics and economics, from school
  to university. Check your exam's rules first: most exams that allow a TI-84 do not allow a phone.
- **Engineers, scientists and technicians** who want constants, engineering notation, matrices
  and quick plots without opening a computer algebra system.
- **People who work with money**: accountants, shop owners, and anyone comparing loans.
- **Everyone else.** You do not need any of the advanced features to benefit from them. The app opens
  in Basic mode, which looks like a pocket calculator and stays out of your way. What you get over the
  one that came with your phone is accuracy and speed:
  - **Accuracy.** Sums are calculated exactly wherever that is possible, not rounded at each step.
    `0.1+0.2-0.3` is 0 and `1/3*3` is 1. Ordinary floating-point arithmetic makes the first one
    about 5.6E-17.
  - **Speed.** A typical line takes about a millionth of a second to calculate on a desktop computer, so
    the answer is there as soon as you ask for it.
  - **Peace.** No advertisements, no account, no tracking, no permissions. The app itself never
    connects to the internet; the link to the manual opens your browser.

## What it does not do

OxiCalc is a calculator, not a computer algebra system: it calculates derivatives and integrals as
numbers, but does not simplify, differentiate or integrate formulas. It has no programming. Numerical
results that cannot be exact carry about 15 significant digits, of which ten are shown.

## Status

Pre-alpha. v0.1–v0.14 are done: basic, scientific and finance modes,
packages for Linux, mobile apps, exact arithmetic, complex numbers, derivatives and integrals, and 3D graphs. The Android app is in use on a real
phone and works well there. See [ROADMAP.md](ROADMAP.md).

## Manual

**[The OxiCalc manual](docs/manual/README.md)** explains every feature with a worked example from everyday
life, mode by mode: [Basic](docs/manual/basic-mode.md), [Scientific](docs/manual/scientific-mode.md) and
[Finance](docs/manual/finance-mode.md). It also has chapters for developers, on the
[architecture](docs/manual/architecture.md), the [implementation decisions](docs/manual/decisions.md) and
[contributing](docs/manual/contributing.md). In the app, open it with **Setup → Manual**.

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

- [docs/manual/](docs/manual/README.md) — the manual, for users and developers
- [ROADMAP.md](ROADMAP.md) — milestones, scope, and out-of-scope lists
- [AGENTS.md](AGENTS.md) — contribution and coding-agent conventions
- [docs/DECISIONS.md](docs/DECISIONS.md) — decision registry
- [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md) — dependency policy and inventory
- [docs/PACKAGING.md](docs/PACKAGING.md) — packages, repositories, signing keys, releases
- [docs/RUNBOOK.md](docs/RUNBOOK.md) — build, test, and release operations
- [docs/journal/](docs/journal/) — session journal (read latest at session start)

## Support OxiCalc

If OxiCalc is useful to you, you can buy its author a drink:

[![Donate with PayPal](assets/paypal-donate-button.png)](https://www.paypal.com/donate/?business=4QYDZY4RP8V8L&no_recurring=0&item_name=Thanks+heaps!+You+rock!&currency_code=AUD&source=qr)
<img src="assets/DonationQRCode.png" alt="OxiCalc Donation QR Code (PayPal)">

## License

GPL-3.0-or-later. See [LICENSE](LICENSE). The libraries OxiCalc is built on are credited in the
[acknowledgements](docs/manual/acknowledgements.md).

*Photo: [TI-84 Plus front](https://commons.wikimedia.org/wiki/File:TI-84_Plus_front.jpg) by Kevauto,
[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), reduced in size. TI-84 Plus is a
product of Texas Instruments, which has no connection with OxiCalc.*
