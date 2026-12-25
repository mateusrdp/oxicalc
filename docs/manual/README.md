# The OxiCalc manual

For OxiCalc 0.11. In the app, **Setup → Manual** opens this page.

## Start here

1. [Introduction](introduction.md): what OxiCalc is, where the idea comes from and who it is for.
2. [Getting started](getting-started.md): the window, typing, history, Setup, phones, and what to do when something goes wrong.

## Using the calculator

Each chapter stands on its own. Go straight to the one you need.

| Mode | Key | Chapter | What it is for |
|---|---|---|---|
| Basic | **±** | [Basic mode](basic-mode.md) | Bills, discounts, areas, running totals |
| Scientific | **ƒ** | [Scientific mode](scientific-mode.md) | Overview of the four topics and the settings they share |
| | **ƒ √** | [Calculator](scientific-calculator.md) | Functions, exact results, constants, variables, equations, polynomials |
| | **ƒ σ** | [Statistics](scientific-statistics.md) | Lists, averages, regression, probability |
| | **ƒ [ ]** | [Matrices](scientific-matrices.md) | Systems of equations, tables of numbers |
| | **ƒ ∿** | [Graphs](scientific-graphs.md) | Plots, tracing, tables of values |
| | **ƒ ∿ 3D** | [Graphs in 3D](scientific-surfaces.md) | Quantities that depend on two others |
| Finance | **$** | [Finance mode](finance-mode.md) | Loans, savings, investments, depreciation, pricing |

[Reference](reference.md): every operator, function, constant, shortcut and error message in one place.

## For developers

1. [Architecture](architecture.md): the crates, the flow of a key press, the state files.
2. [The engine](engine.md): tokenizer, parser, evaluator and exact arithmetic.
3. [Numerical methods](mathematics.md): solver, polynomials, statistics, finance, matrices, graphs.
4. [The interface](interface.md): the Slint view, panels, keypad and touch.
5. [Implementation decisions](decisions.md): what each one gains and what it costs.
6. [Contributing](contributing.md): building, testing, packaging, and adding a feature.

[Acknowledgements](acknowledgements.md): the people and projects OxiCalc is built on.

## How examples are written

- `1/3+1/4` is something to type. On the keypad, `÷` enters `/` and `×` enters `*`.
- **Enter** is the wide key at the bottom right. It shows **=** on the input line and **✓** in a panel.
- **Ctrl+E** is a keyboard shortcut. On a Mac, Slint's Control key is **⌘**.
- A key is named by the symbol on it. On a computer, rest the pointer on a key to see its name in words.

Every example is worked through by an automated test in the real window, so the results you see here
are the ones the app gives.
