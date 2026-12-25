# Architecture

This chapter is for anyone who wants to change or reuse the code. It explains how the parts fit together; the chapters after it look inside
them. Decisions are cited as D-*nnn*: [Implementation decisions](decisions.md) summarises them, and the
[registry](../DECISIONS.md) has the full reasoning with measurements.

## The workspace

| Crate | What it is | Depends on |
|---|---|---|
| `oxicalc-core` | The expression engine: text in, number out | Nothing but the standard library |
| `oxicalc-app` | The app: state, numerical methods, panels and view, as a library with a thin binary | `oxicalc-core`, Slint, and a few libraries |
| `oxicalc-android` | Android's entry point, about ten lines | `oxicalc-app`, Slint |

`oxicalc-core` knows nothing about screens, files or platforms. It can be used in another program as it is:

```rust
use oxicalc_core::{ExactDomain, Settings, evaluate};

let result = evaluate::<ExactDomain>("1/3+1/4", Settings::default(), &|_name| None)?;
assert_eq!(result.to_string(), "7/12");
```

Outside of the crates:

| Folder | Content |
|---|---|
| `ios` | A hand-written Xcode project that runs cargo, and its UI test |
| `packaging` | One script per package format, signing, and tests that install the packages |
| `fastlane` | Texts and pictures for Android app stores |
| `docs` | This manual, the decision registry, dependencies, runbook, journal |

## Layers in the app

```mermaid
flowchart TB
    view["View: ui/*.slint"]
    app["app.rs: routes input, updates the window"]
    panels["panels/ and form.rs: one Panel per tool"]
    model["model.rs: settings, variables, lists, matrices, graph, history, ans"]
    plot["plot.rs, space.rs: what graphs show in 2D and 3D"]
    math["math/: numerical methods, pure functions"]
    core["oxicalc-core: parse and evaluate"]
    files[("TOML files")]

    view -- callbacks --> app
    app -- properties and models --> view
    app --> panels
    app --> model
    panels --> model
    panels --> math
    model --> plot
    plot --> math
    model --> core
    math --> core
    model <--> files
```

The rules that keep it simple:

- **Rust owns all state.** The view only displays it and reports what the user does.
- **`math/` is pure.** It has no access to the view, to files or to shared state, so it can be tested with numbers alone.
- **One way in.** A key on the keypad is sent through the window as a key event, exactly as if it had been typed. Keyboard and keypad cannot
  behave differently.
- **One way out.** After every action, `App::show` brings the window up to date with the state. Lists are compared row by row, so only what changed
  is touched.

## What happens when you press Enter

1. The window's `FocusScope` in `app.slint` sees the key before the input line does and calls `run(Command.enter)`.
2. `handle` in `app.rs` passes it to `App::run`. With no panel open, that is `App::evaluate`.
3. `Model::evaluate` parses the line and evaluates it in `ExactDomain`, or in `ComplexDomain` if complex results are on, with the settings, the effort that integrals may take, and a function that looks up names: `ans`, constants in braces, and
   variables.
4. The tokenizer splits the text, the parser builds a tree, and the evaluator walks it. See [The engine](engine.md).
5. A finite result becomes `ans` and goes into the history. An error leaves the line as it is and moves the caret to the place it names. Overflow and
   missing real results are not stored (D-024).
6. `App::show` updates the window. `format.rs` turns the number into text according to notation and number format.

With a panel open, step 2 leads to `Panels::enter` instead. It selects the first row that lacks a value, or calls the panel's `submit`, whose
`Outcome` says what to show on the card and what becomes `ans`.

## Modules of `oxicalc-app`

| Module | Task |
|---|---|
| `lib.rs`, `main.rs` | `run(state_dir)` opens the window. The binary is for the desktop and iOS |
| `app.rs` | Commands, shortcuts, and the synchronisation of state and view |
| `model.rs` | The state that the input line and the panels share, and how names are resolved |
| `keypad.rs` | Every keypad as data: labels, texts, commands, colours, widths |
| `form.rs` | Rows of text, choices and links, with selection and editing |
| `panels/` | One type per tool, implementing `Panel` |
| `card.rs` | The result card, which can be written again in another notation |
| `format.rs`, `approx.rs` | Numbers and errors as text; fractions that match a decimal |
| `history.rs` | Calculations of the session, and recalling them |
| `constants.rs`, `picker.rs` | The constants, and the searchable list |
| `plot.rs`, `space.rs` | The state of the plots in 2D and in 3D |
| `graphing.rs` | What both share: evaluating with limited work, and describing values |
| `graph.rs` | What is saved of them |
| `picture.rs` | Memory for the picture of the surfaces |
| `config.rs`, `variables.rs`, `lists.rs`, `matrices.rs`, `storage.rs` | Contents of the state files, and reading and writing them |
| `math/` | See [Numerical methods](mathematics.md) |
| `ui_tests.rs`, `ui_tests/manual.rs` | Tests in the real window, without a screen |

## State files

`Stored<T>` in `storage.rs` pairs a value with its file. It can be read freely, but only `update` changes it, and `update` always saves. Memory and disk
therefore cannot drift apart.

| File | Content | Example |
|---|---|---|
| `config.toml` | Settings | `mode = "scientific"` |
| `variables.toml` | Variables and the memory | `a = 42`, `b = "2/3"`, `c = 0.1`, `d = "√2/2"`, `z = "3+4i"` |
| `lists.toml` | `l1` to `l6` | `l1 = [31.0, 28.0]` |
| `matrices.toml` | `a` to `j` and `ans`, as rows | `a = [[1, "1/2"], [0.5, 2]]` |
| `graph.toml` | Functions, windows, table, and whether 2D or 3D is shown | `[[functions]]` and `[[surfaces]]` with `expression` and `enabled` |

- **A whole number** without a point is exact. **Text** is an exact or a complex number as the calculator writes it, and is read by the engine itself. Inside of text, too, a number with a point or an exponent is a float: `"√2/2+0.5i"`. **A number with a
  point** is a float.
- A file is written next to the old one and then renamed, so a crash cannot leave half a file.
- A file that cannot be read is reported on the terminal, and the defaults are used. An unknown name in it is an error, so that a typing mistake does not silently lose data.
- Newer versions read the files of older ones. The other direction is not guaranteed.

Which folder it is depends on the system; see [Getting started](getting-started.md#what-is-saved-and-where). On Android the system names the folder, so
`run` receives it from the caller.

## Dependencies

Everything that ships in the program, apart from what these bring along themselves:

| Crate | Used for | Why not write it, or use another |
|---|---|---|
| [`slint`](https://slint.dev) | The window, on every platform | One native toolkit for desktop, Android and iOS, compiled ahead of time |
| [`serde`](https://serde.rs), [`toml`](https://github.com/toml-rs/toml) | State files | A hand-written format would cost more than it saves |
| [`statrs`](https://github.com/statrs-dev/statrs) | Binomial, Poisson and Student t distributions, normal density | Tail probabilities are easy to get wrong |
| [`libm`](https://github.com/rust-lang/compiler-builtins) | `erfc` for the normal distribution, `frexp` and `ldexp` for determinants | More accurate than the one in `statrs`; Slint brings it anyway |
| [`nalgebra`](https://nalgebra.org) | Storage of matrices, LU factorization, complex floats for the roots of polynomials | Well tested; only its `std` feature is used |
| [`webbrowser`](https://github.com/amodm/webbrowser-rs) | Opens this manual | Slint can open links itself, but not on Android; its desktop backend already contains this crate |

For tests only: `i-slint-backend-testing` and `i-slint-core`, which drive the window without a screen and have to match Slint's version exactly, and `png`, which
writes the pictures of this manual.

The policy is *standard library first, few dependencies, each one justified*. A new one needs an entry in [DEPENDENCIES.md](../DEPENDENCIES.md) and in the decision registry.
