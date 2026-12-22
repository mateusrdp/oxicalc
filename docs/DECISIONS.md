# Decision registry

Each decision gets an ID, date, status, and rationale.
Statuses: `proposed` | `accepted` | `superseded` (by D-xxx).

## D-001 — License: GPL-3.0-or-later (accepted, 2026-12-18; reconfirmed same day)

The kickoff brief specifies MPL-2.0 (§2/§4/§7, paired with Slint's
royalty-free option). The product owner chose **GPL-3.0-or-later** instead —
confirmed at kickoff, then explicitly reconfirmed after the kickoff text was
restored and the conflict was re-raised. SPDX identifier:
`GPL-3.0-or-later`. Slint remains under its royalty-free option (D-003),
which is compatible either way.

## D-002 — Stack: Rust + Slint (accepted, 2026-12-18)

Native cross-platform desktop app with a keyboard-driven UI. Slint 1.19
chosen for the declarative UI; Rust for the engine.

Amended by D-036 (2026-12-21): the UI is no longer keyboard-driven —
keyboard and mouse/touch in parallel, with an on-screen GUI input layer.
The Rust + Slint stack itself is unchanged.

## D-003 — Slint license: royalty-free option (accepted, 2026-12-18)

Slint is dual-licensed (GPL-3.0-only or royalty-free commercial terms).
We use the royalty-free option; the app itself remains GPL-3.0-or-later.
F-Droid compatibility to be verified at the packaging milestone.

## D-004 — Public repository (accepted, 2026-12-18)

`https://github.com/mateusrdp/oxicalc`, created via `gh` CLI, no README at
creation time.

## D-005 — Branch model: bootstrap main once (accepted, 2026-12-18)

Initial scaffold is committed to `main`, pushed once, and `main` is then
locked with branch protection (PR required, CI check required). All work
flows feature branch → PR → `develop`. Milestones merge to `main` with tags.

## D-006 — One milestone per session + journal protocol (accepted, 2026-12-18)

Each session implements exactly one milestone, ends with green gates, and
writes a journal entry (≤ 30 lines) in `docs/journal/`. Session start reads
the latest entry.

## D-007 — Hand-rolled Pratt parser in oxicalc-core (accepted, 2026-12-18)

A parser-generator or combinator crate (mel, pest, ...) was evaluated and
rejected: the custom domain abstraction (D-008) and TI-84 percent semantics
require full control over grammar and evaluation hooks. A hand-rolled Pratt
parser (~300 lines) keeps `oxicalc-core` dependency-free.

## D-008 — Evaluator generic over a numeric domain (accepted, 2026-12-18)

The expression evaluator is generic over a `Domain` trait abstracting the
numeric type. The float backend ships in v0.1; an exact/rational backend can
be added later without rewriting tokenizer, parser, or evaluator.

## D-009 — Config stack: serde + toml, platform config dir (accepted, amended by D-012, 2026-12-18)

Config persistence uses `serde` (derive) + `toml`, written to
`<config dir>/oxicalc/config.toml` (XDG on Linux, `~/Library/Application
Support` on macOS, `%APPDATA%` on Windows). Hand-rolling TOML parsing was
rejected: format-compatibility and maintenance cost outweigh two permissive
deps (policy rule 2 satisfied: justified here and in `DEPENDENCIES.md`).
Config-path logic lives in `oxicalc-app`, never in `oxicalc-core` (D-007).
v0.1 stores `mode` ("basic") and `angle_unit` (default `deg`; consumed in
v0.2). A missing config file loads as defaults; corrupt content is an error,
not a silent reset. (Error handling amended by D-012: v0.1 actually falls
back to defaults with a warning.)

## D-010 — TI-84 expression semantics adopted in v0.1 (accepted, 2026-12-18)

The v0.1 engine reproduces TI-84 Plus expression semantics, verified during
implementation (golden tests cite the reference behavior):

- `%` is a literal postfix operator meaning `/100`, and binds tighter than
  `^` (TI-84: `4^50%` = 2, `200+10%` = 200.1).
- `^` is right-associative (`2^3^2` = 512); `*` and `/` are left-associative
  (`8/2*4` = 16); unary minus binds looser than `^` (`-2^2` = -4).
- `0^0` = 1; division by zero is an error, not infinity.
- Error display mapping: DivideByZero → "ERR: DIVIDE BY 0"; unknown
  identifier or unsupported constant → "ERR: UNDEFINED" (a real TI-84
  string); any other parse/eval failure → "ERR: SYNTAX"; NaN result →
  "ERR: NONREAL ANS"; overflow → "ERR: OVERFLOW".
- Identifiers are lowercased at lex time, so `ANS`, `Ans`, and `ans` all
  resolve to the same variable.

## D-011 — v0.1 display format: 10 decimal places, not TI-84 significant digits (accepted, 2026-12-18; resolved by v0.2 task 8)

`format_result` renders fixed-point with up to 10 decimal places (trailing
zeros and a dangling dot trimmed) and auto-falls back to `{:.9e}` at
|v| >= 1e10 or |v| < 1e-9. The TI-84 FLOAT mode instead shows 10
*significant digits* — e.g. the TI-84 renders `123456.789123456` as
`123456.7891`, where v0.1 shows all ten decimal places. The deviation is
deliberate for v0.1: the milestone plan specified `{:.10}`, and ROADMAP v0.2
owns display notation (NORMAL/SCI/ENG modes, fraction/decimal toggle). Do
not "fix" this ad hoc in later milestones; fold it into the v0.2 notation
work instead.

**Resolved:** v0.2 task 8 (session 03) replaced the fixed 10-decimal
rendering with `format_result_with`: NORMAL now replicates TI-84 FLOAT —
10 significant digits, auto-switch to scientific outside
0.001 ≤ |x| < 1e10 (research §6; the plan's 0.01 lower bound was
superseded by cited sources). The `{:.10}` deviation is retired; the
fraction layer is D-016.

## D-012 — Corrupt config falls back to defaults with a warning (accepted, 2026-12-18)

Amends D-009. `load_config` treats an unreadable or unparseable config file
as "no config": it prints a warning to stderr and runs with defaults
instead of aborting. This is a deliberate v0.1 simplification (review
finding M1): a broken config file should not brick the calculator, and v0.1
has no settings UI to repair it interactively. Revisit once v0.2 adds a
settings surface, where a corrupt file can be surfaced and rewritten.

## D-013 — Configurable input-length and parser-depth limits (accepted, 2026-12-18)

Review finding M3 (unbounded parser recursion) is fixed on both sides, with
the caps parameterised in user-accessible settings. v0.1 has no settings UI,
so the user-accessible surface is the TOML config file
(`max_input_length`, `max_expression_depth`; both default 256, forward-
compatible via `#[serde(default)]`).

- Core: `parser::Limits { max_depth }` + `parse_with_limits`; every
  recursive descent enters `parse_expr`, so one depth check bounds stack
  usage for parenthesised, unary and right-associative `^` chains. Flat
  chains (`1+1+1+...`) iterate in one frame and are bounded by the input
  length cap instead. Exceeding the limit yields
  `CalcError::ExpressionTooDeep { depth }`.
- App: typing is capped by key interception in `capture-key-pressed`
  (navigation keys pass; plain characters and paste are consumed at the
  cap), with a submit-time backstop for non-keyboard paste paths
  (`ERR: INPUT TOO LONG`). Depth errors map to `ERR: EXPRESSION TOO DEEP`.
- Configured values are used as-is, without clamping: 0 is pathological
  but the user's responsibility (documented here, not enforced).

## D-014 — Nested percent (`50%%`) is accepted as repeated /100 (accepted, 2026-12-18)

Review finding M4: the parser applies postfix `%` repeatedly, so `50%%`
evaluates to 0.005. The TI-84's behaviour for repeated percents is not
documented in any citable source found during review, so the behaviour is
kept (simpler than rejecting) and documented in `parser.rs` and here,
flagged for review once a citable reference is available.

## D-015 — Temporary `dead_code` allowance on `oxicalc-app::variables` (accepted, 2026-12-18; resolved in task 9)

Plan task 7 lands the a–Z variable store (`variables.rs`) before its
consumers exist: STO/RCL wiring is task 9. `oxicalc-app` is a binary
crate, so `pub` items nothing in-crate calls trip `dead_code` under
`-D warnings`. The module carries a module-level `#![allow(dead_code)]`
until task 9 wires `load`/`save`/`get`/`store` into `main.rs`. The
allowance must be removed in the task 9 commit, at which point this
decision is resolved. (`#[expect(dead_code)]` was considered and
rejected: in test builds the items are used, so the expectation would be
unfulfilled and fail `--all-targets -D warnings`.)

**Resolved:** task 9 wired the store into `main.rs` (startup load, vars
closure in submit, STO handler) and removed the allowance; every item is
now used in-crate.

## D-016 — Fraction display: display-layer rational approximation, tolerance 1e-12 (accepted, 2026-12-18; tolerance set by user 2026-12-19)

The fraction/decimal toggle shows `a/b` only when a rational approximation of
the float result round-trips within tolerance; otherwise the value renders in
the chosen notation. Mechanism: continued-fraction convergents
(`oxicalc-app/src/approx.rs`, hand-rolled, no deps), denominator cap 10⁶,
relative round-trip tolerance **1e-12**. Improper fractions only (no mixed
numbers); a denominator of 1 prints as a plain integer.

The tolerance is the **user's session-close decision (2026-12-19)**: the
research doc had flagged a refinement to 1e-14 (which would keep π, e and √2
decimal like the TI-84), but the user chose 1e-12 — per D-022, TI-84
fidelity is not the goal. Consequence: in Frac mode π displays as
1146408/364913 (rel err 5.1e-13) and e as 1084483/398959 (rel err
1.77e-13) — both *more precise* than the 10-digit decimal — while √2's best
in-cap fraction (rel err 1.13e-12, research §8) exceeds the tolerance and
stays decimal. Simple rationals (1/3, 3/10, 22/7) convert as before.

This **deviates** from the TI-84's digit caps (≤ 6 numerator digits,
denominator ≤ 9999): the denominator cap is 10⁶ and the round-trip test does
the filtering. The approximate-at-display approach itself was
user-approved at design time. No core changes — v0.9 replaces
approximation with exact rational arithmetic (D-008; renumbered from
v0.8 by D-036).

Note: the research doc §8 cites this approach as "D-015"; that label was a
misprint (registry D-015 is the variables `dead_code` allowance). This entry
is the canonical record.

## D-017 — Named variables a–Z in a separate `variables.toml` (accepted, 2026-12-18)

STO/RCL stores single-letter variables (a–Z; `parse_store_key` accepts one
ASCII letter, case-insensitive) in `<config dir>/oxicalc/variables.toml`,
**separate from `config.toml`**: a corrupt variables file must not wipe user
memory, and config holds mode/settings only (design spec, call 8). Same
load pattern as config: unreadable/corrupt file warns on stderr and starts
empty, never fatal (D-012 family).

ANS is not a STO target (TI-84's ANS is read-only; research §10): the STO
handler rejects anything `parse_store_key` rejects. The v0.1 carry-over is
honoured: `evaluate_with_vars`' single-variable hook is generalised, not
duplicated — the submit closure passed to `evaluate_with_settings` resolves
`ans` from history and every other name against the letter map; unresolved
names stay `ERR: UNDEFINED` (v0.1 mapping). STO with nothing computed yet
(`last_value` is None) is a no-op; errors leave ANS and the input line
intact (TI-84 behaviour).

## D-018 — `nPr`/`nCr` are reserved infix keywords, not dedicated tokens (accepted, 2026-12-18)

`nPr`/`nCr` tokenize as ordinary identifiers (lowercased); the parser's
infix matcher recognises `Ident("npr")`/`Ident("ncr")` with precedence 3
(left-assoc, between `*`/`/` at 2 and `^` at 4). A bare `npr`/`ncr` not used
infix is rejected (`Unexpected`) — the identifiers are effectively reserved,
matching the TI-84's dedicated-key behaviour without inventing new token
variants. The implicit-multiplication pre-pass excludes them from its
right-hand set, so `3 nPr 4` is not parsed as `3 × nPr 4`.

Precedence pins (golden tests): `2+3nPr4` = 2, `2*3nPr4` = 0 (i.e.
`(2*3)nPr4`), `2^3nPr4` = 1680 (i.e. `(2^3)nPr4`). Non-integer or negative
operands → `ERR: DOMAIN` (research §4/§5).

## D-019 — `π` is a glyph alias of `pi` (accepted, 2026-12-18)

The tokenizer maps the Unicode character `π` (U+03C0) to `Ident("pi")`;
`Pi`/`PI` already lowercased to the same identifier. Rationale: the TI-84's
π key produces the same constant, and users typing `2π` get implicit
multiplication with the constant (design call 4). `π` is the **only** Unicode
math glyph in v0.2; anything beyond is deferred (design out-of-scope list).

## D-020 — Overflow bounds follow the f64 range, not the TI-84 display limits (accepted, 2026-12-18)

Research §10 ruling: **DEVIATE**. The TI-84 refuses values beyond its display
range (factorial overflows past 69! ≈ 1.7e98; `e^x` input is capped at
230.25850929940). OxiCalc's float backend instead uses the f64 range:
170! = 7.257415615307999e306 computes; n ≥ 171 overflows to ±inf →
`ERR: OVERFLOW` (the existing v0.1 mapping). `exp` computes up to x ≈ 709.78
(exp(709) = 8.218e307; exp(710) = inf → `ERR: OVERFLOW`); same inf→OVERFLOW
path for nPr/nCr overflow. Non-integer/negative factorial and nPr/nCr
operands remain `ERR: DOMAIN` (D-018). Pinned by golden/domain tests.

## D-021 — Trig of π multiples uses f64 π, not the TI's 14-digit π (accepted, 2026-12-18)

Research §1 ruling: **DEVIATE** (archaic-TI family). The TI-84 evaluates trig
of π multiples against a ~14-digit π approximation, so e.g. its cos(π) is not
exactly −1. OxiCalc uses `std::f64::consts::PI`, giving the IEEE-exact
results: sin(π) = 1.2246467991473532e-16, cos(π) = −1, tan(π/2) =
1.633123935319537e16, sin(π/6) = 0.49999999999999994. All pinned in
`golden_table_v2` with the f64 reference values (Wolfram-cited); DEG-mode
counterparts likewise (cos(90°) = 6.123233995736766e-17 → display
"6.123233996E-17"). The deviation is invisible at display precision except
in these edge cases, where the golden tests document it.

## D-022 — TI-84 is inspiration, not spec: prefer the most precise form (accepted, 2026-12-19)

Product principle stated by the owner at v0.2 session close: "TI-84 is only
and INSPIRATION. Always prefer the most precise form and implementation."
Where TI-84 behaviour and precision conflict, OxiCalc chooses precision —
this confirms D-020 (f64 overflow range over TI display limits), D-021 (f64
π over the TI's 14-digit π) and the D-016 tolerance (1e-12, so π/e display
as their best in-cap fractions). TI-84 fidelity still guides *semantics*
(error classes, operator precedence, key mental model) and *display style*
(NORMAL/SCI/ENG shapes), but is not a correctness target where the two
diverge. Future milestones: when research surfaces a TI-84 quirk that
reduces precision, record the deviation here-family rather than replicate
the quirk.

v0.3 confirmation (2026-12-20): the finance/TVM and solver math compute
in f64, not the TI-84's 14-digit internal precision (research §1); the
PMT closed form is derived from the equation of value rather than quoted
from the glyph-garbled guidebook text (research §1; S8-verified,
mortgage residual −2.9e-11).

## D-023 — Headless UI contract tests via i-slint-backend-testing (accepted, 2026-12-19)

The non-finite-commit contract (D-024) lives in the app layer and is
invisible to core golden tests. Session-03 review ruling: pin it with
headless UI tests. `i-slint-backend-testing` is an internal slint crate
with no semver and must exactly match the slint version, hence the exact
pin `=1.19.1` (dev-dependency only, never shipped). `init_no_event_loop()`
runs once per process; tests invoke the generated `invoke_*` callbacks
synchronously against in-memory state — no event loop, no window system,
no file I/O. To make the real wiring testable, the callback setup was
extracted from `main()` into `wire_callbacks(ui, cfg, variables, history,
last_value, menu)`; `main()` calls it. Worked example:
`oxicalc-app/src/ui_tests.rs`.

## D-024 — Non-finite evaluation results never commit (accepted, 2026-12-19)

`evaluate` returns `Ok(inf)` / `Ok(NaN)` for overflow and non-real results
(D-020/D-021, golden-pinned) — that pass-through is deliberate. The app
layer must not treat those as successes: `last_value`, `history.push` and
the input-line clear are gated on `value.is_finite()`, extending the D-017
contract (errors leave state untouched) to the Ok side. Display already
maps inf/NaN to `ERR: OVERFLOW` / `ERR: NONREAL ANS` (format.rs). Without
the gate, `exp(710)` stored +inf in ANS and `1/ans` then silently returned
0. Pinned by `ui_tests::non_finite_results_never_commit_to_ans` and
verified on the live UI (Xvfb).

## D-025 — `statrs` for statistical distributions in `oxicalc-app` (accepted, 2026-12-19)

Task 5 lands the distributions module (`distributions.rs`: validated
normal/binomial/Poisson/Student-t pdf/cdf wrappers). Reimplementing the
underlying specials (normal CDF via erf, binomial tail sums, incomplete
gamma/beta for Poisson and t) from scratch invites numerical error;
`statrs` provides accurate, widely used algorithms. Research §5 ruling:
the contract is agreement with published TI-84/table values, while
internal algorithms may deviate from TI's — statrs's algorithms supersede
TI internals where they differ.

`statrs = { version = "0.18", default-features = false }` in
`oxicalc-app` only; `oxicalc-core` stays dependency-free (D-007/D-008).
`default-features = false` drops the optional `nalgebra` and `rand`
features (0.18's defaults), which this module does not need.

Version pin rationale (verified against the crates.io dependency API):
0.18.0's only non-optional dependencies are `approx ^0.5` and
`num-traits ^0.2.14` with **default (std) features**, so numerics run
through std `f64` math — the reference path the golden tests are pinned
against (Devore/NIST/table values verified with independent std-math
reference computations). 0.19.x flips `num-traits` to
`default-features = false, features = ["libm"]` (libm-based math for
no_std portability) and adds a `thiserror` dependency; a later task may
re-evaluate 0.19 once golden values are re-verified against it.

License: MIT — permissive, GPL-3.0-compatible (policy item 4).
Transitive additions: `approx` + `num-traits` only (verified with
`cargo tree` after the manifest change).

## D-026 — Stat lists get their own store, not the a–Z map (accepted, 2026-12-19)

Design call DC-2 (v0.3 design spec). Stat lists `L1`..`L6` (the TI-84's
six) live in a dedicated `lists.rs` store persisted to
`<config dir>/oxicalc/lists.toml`, a sibling of `variables.toml` — not in
the a–Z scalar store: lists are vectors, shape-incompatible with
`BTreeMap<char, f64>`. Modelled on `variables.rs` (D-017): same load
pattern (missing file → empty store; unreadable/corrupt content errors and
the caller degrades with a warning, never fatal — D-012 family),
deterministic `BTreeMap` serialization, names accepted case-insensitively
and stored lowercase (`l1`..`l6`); anything else is
`ListsError::InvalidName`. Corrupt or hand-edited files error at load
rather than silently dropping entries. Lists are **not** expression
variables: the evaluator never resolves `L1` (a Stat-mode concern only);
expression-level list access is a recorded, unbuilt later extension.

Temporary module-level `#![allow(dead_code)]` on `lists.rs` (D-015
precedent): the store lands in plan task 2, before its consumers — Stat
mode UI wires it in task 6b — and `oxicalc-app` is a binary crate, so
unused `pub` items trip `dead_code` under `-D warnings`. The allowance
must be removed when task 6b wires the store into `main.rs`, at which
point this entry's allowance clause is resolved.

Status (Task 6b, 2026-12-20): the module-level allowance is removed — the
Stat-mode UI (`main.rs`) consumes the store (list editor, 1-Var,
regression pickers). One scoped allow remains: `Lists::clear` has no
wired consumer yet (TI's STAT ▸ EDIT ▸ Clear Entry is outside Task 6b's
approved callback set; the list editor clears an entry by committing an
empty value list), so it stays behind a scoped `#[allow(dead_code)]` with
a reason comment until the clear-entry UI task lands. Store semantics:
lists are sparse — a never-stored name reads back as `None`, and `clear`
removes the entry entirely (Task 2 review carry m2).

## D-027 — Temporary `dead_code` allowance on `oxicalc-app::stats` (accepted, 2026-12-19)

Task 3 lands the 1-Var stats math (`stats.rs`: `OneVarStats`,
`one_var_stats`, `StatsError`) before its consumers exist: the Stat-mode
UI wires it in tasks 5/6b. `oxicalc-app` is a binary crate, so `pub`
items nothing in-crate calls trip `dead_code` under `-D warnings`. The
module carries a module-level `#![allow(dead_code)]` (D-015 precedent;
same pattern as D-026's allowance clause for `lists.rs`) until the task
that wires `one_var_stats` into `main.rs` removes it, at which point this
entry's allowance clause is resolved.

Status (Task 6b, 2026-12-20): resolved — the module-level allowance is
removed; the Stat-mode 1-Var Stats result panel (`main.rs`) consumes
`one_var_stats` directly.

## D-028 — Temporary `dead_code` allowance on `oxicalc-app::regression` (accepted, 2026-12-19)

Task 4 lands the regression math (`regression.rs`: `LinReg`, `QuadReg`,
`ExpReg`, `LnReg`, `linreg`, `quadreg`, `expreg`, `logreg`, `RegError`)
before its consumers exist: the Stat-mode UI wires it in task 6b.
`oxicalc-app` is a binary crate, so `pub` items nothing in-crate calls
trip `dead_code` under `-D warnings`. The module carries a module-level
`#![allow(dead_code)]` (D-015 precedent; same pattern as D-026/D-027's
allowance clauses for `lists.rs`/`stats.rs`) until the task that wires
the regressions into `main.rs` removes it, at which point this entry's
allowance clause is resolved.

Status (Task 6b, 2026-12-20): resolved — the module-level allowance is
removed; the Stat-mode regression flow (`main.rs`) consumes all four
regression types through the overlay picker and result panel.

## D-029 — Temporary `dead_code` allowance on `oxicalc-app::distributions` (accepted, 2026-12-19)

Task 5 lands the distributions math (`distributions.rs`: `normal_pdf`,
`normal_cdf`, `binom_pdf`, `binom_cdf`, `poisson_pdf`, `poisson_cdf`,
`t_pdf`, `t_cdf`, `DistError`) before its consumers exist: the Stat-mode
UI wires it in task 6b. `oxicalc-app` is a binary crate, so `pub` items
nothing in-crate calls trip `dead_code` under `-D warnings`. The module
carries a module-level `#![allow(dead_code)]` (D-015 precedent; same
pattern as D-026/D-027/D-028's allowance clauses for
`lists.rs`/`stats.rs`/`regression.rs`) until the task that wires the
distributions into `main.rs` removes it, at which point this entry's
allowance clause is resolved.

Status (Task 6b, 2026-12-20): resolved — the module-level allowance is
removed; the Stat-mode distribution flow (`main.rs`) consumes the pdf/cdf
wrappers through the overlay picker, with UI-side finite-input validation
so ±inf never reaches the math (Task 5 carry, ruling 3).

## D-030 — Temporary `dead_code` allowance on `oxicalc-app::finance` (accepted, 2026-12-20)

Task 7 lands the finance math (`finance.rs`: `Tvm`, `SolveFor`,
`tvm_solve`, `simple_interest`, `compound_interest`, `continuous_interest`,
`FinanceError`) before its consumers exist: the Finance-mode UI wires it
in task 8. `oxicalc-app` is a binary crate, so `pub` items nothing in-crate
calls trip `dead_code` under `-D warnings`. The module carries a
module-level `#![allow(dead_code)]` (D-015 precedent; same pattern as
D-026/D-027/D-028/D-029's allowance clauses for
`lists.rs`/`stats.rs`/`regression.rs`/`distributions.rs`) until the task
that wires `tvm_solve` and the interest functions into `main.rs` removes
it, at which point this entry's allowance clause is resolved.

Status (Task 8, 2026-12-20): resolved — the module-level allowance is
removed (clippy `-D warnings` stays clean without it); the Finance-mode UI
(`main.rs`) consumes `tvm_solve` through the TVM solver overlay and the
three interest functions through the interest quick tools, with
UI-side parsing (`parse_tvm_field` / `parse_interest_param`) gating
non-finite buffers before they reach the math (ruling 1c).

## D-031 — Temporary `dead_code` allowance on `oxicalc-app::solver` (accepted, 2026-12-20)

Task 9 lands the solver math (`solver.rs`: `solve`, `solve_equation`,
`SolveOutcome`, `SolveError`) before its consumers exist: the Solver-mode
UI wires it in task 10 (task 9 adds only the `mod solver;` declaration).
`oxicalc-app` is a binary crate, so `pub` items nothing in-crate calls
trip `dead_code` under `-D warnings`. The module carries a module-level
`#![allow(dead_code)]` (D-015 precedent; same pattern as
D-026/D-027/D-028/D-029's allowance clauses for
`lists.rs`/`stats.rs`/`regression.rs`/`distributions.rs` and D-030's for
`finance.rs`) until task 10 wires the Solver-mode UI onto `solve_equation`
and removes it, at which point this entry gains a resolution status
clause.

Status (Task 10, 2026-12-20): resolved — the module-level allowance is
removed (clippy `-D warnings` stays clean without it); the Solver panel UI
(`main.rs`, Ctrl+E overlay reachable from any mode per DC-1) consumes
`solve_equation` through the equation/guess/bounds flow, with UI-side
pre-validation (guess outside both bounds → inline "ERR: BAD GUESS" before
the math call, per Task 9's bounds hard-constraint ruling) and `SolveOutcome`
root + iteration count rendered on the result card.

## D-032 — Singleton and empty stat-list semantics, the R2 ruling (accepted, 2026-12-20)

Task 3's 1-Var Stats math had to pin two inputs for which the TI-84
documents no behavior (research §3, R2 ruling):

- **Singleton list `[x]` (n=1):** `Sx` requires division by (n−1) = 0.
  The TI ROM computes Sx through a shared FP division with divisor (n−1)
  (S6 stats-re.md, `_Minus1` at 3A:677C), so n=1 is division by zero
  on-device; community sources conflict (claims of 0, NaN, and errors),
  none authoritative. The guidebook's only documented stance on an
  undefined std dev is the freqlist precedent (S1 p. 200: undefined,
  values not displayed). **Ruling: `sx = NaN` (undefined)** — NaN follows
  the guidebook's undefined-result precedent and the ROM's divide-by-(n−1)
  structure, not a community claim. `σx` (population std dev, divisor
  n=1) is defined: **σx = 0.0**.
- **Empty list:** **`Err(Empty)`** — an OxiCalc convention; the TI-84
  guidebook does not document 1-Var Stats on an empty list.

Implemented in `stats.rs` (`OneVarStats.sx`/`sigma_x` doc comments +
`StatsError::Empty`, pinned by the `empty_and_singleton` tests). A
documented deviation from TI's *undocumented* behavior in the D-022
family: semantics fidelity where TI is silent.

## D-033 — Regression naming pin: y = ax + b, a = slope (accepted, 2026-12-20)

TI's two linear-regression variants disagree: `LinReg(ax+b)` gives
a=slope, b=y-intercept (S1 p. 201); `LinReg(a+bx)` swaps them
(a=intercept, b=slope, S1 p. 202) (research §4). OxiCalc's
`LinReg { a, b, r, r2 }` pins **y = ax + b (a = slope, b = y-intercept)**,
matching TI's `LinReg(ax+b)`. The pin is fixed by the Task-4 anchors
(`{(1,2),(2,4),(3,6)}` → a=2, b=0; ROM cross-check L1={1..5},
L2={6,11,18,27,38} → a=8.0, b=−4.0, S6/S8) and recorded in a code
comment in `regression.rs` per the research §4 ruling. ExpReg/LnReg
follow TI's pinned model forms (y = a·bˣ; y = a + b·ln(x), S1 p. 202).

## D-034 — Solver algorithm deviations per DC-4 (accepted, 2026-12-20)

Task 9's solver (`solver.rs`) deviates from the RE-documented TI
behavior (research §6) where TI publishes no algorithm:

- **Hybrid Newton (numerical derivative) with bisection fallback** when
  the derivative is ~0 or a step leaves the bracket — TI's internal
  algorithm is undocumented; DC-4 pins the hybrid.
- **Iteration cap ~100** with a scale-aware relative tolerance; no
  user-configurable tolerance — TI's TOL NOT MET error (S1 p. 397) is
  unreachable by design.
- **`NoConvergence` conflates** TI's ITERATIONS and NO SIGN CHNG error
  classes (S1 p. 396) into one inline message: the 2010 guidebook
  documents no Iterate softkey, so OxiCalc's explicit iterate-on-Enter UX
  has no TI counterpart to split against; the conflation is documented
  at the decision site in `main.rs`.
- **Iteration count shown** on the result card — an addition, not a
  replication (the Solver chapter shows no count; "iterations" appears
  only in SinReg, S1 p. 204, and amortization, p. 389).
- **Bounds are a hard constraint:** `solve`/`solve_equation` never return
  a root outside [left−tol, right+tol] (Task 9 ruling); TI's BAD GUESS
  error (S1 p. 394) is enforced as UI pre-validation (Task 10) rather
  than a math-layer error class.

Semantics fidelity (real-only, equation=0, guess+bounds,
closest-to-guess) is replicated per DC-5/research §6; the algorithm is
OxiCalc's own (D-022 family).

## D-035 — Polynomial real roots: design and even-multiplicity limitation (accepted, 2026-12-20)

The TI-84 Plus has no built-in polynomial-root finder (D-022; the
guidebook lists "Polynomial Root Finder and Simultaneous Equation
Solver" only as a downloadable application, S1 p. 251 / p. 295). This is
a new OxiCalc feature with no TI behavior to replicate: ruling DEVIATE
(research §7), design pinned by DC-6. Shipped in `oxicalc-app/src/poly.rs`
(task 11):

- **Real roots only**, sorted ascending, deduplicated within
  `1e-9 · max(1, |a|, |b|)`; **no degree cap** (DC-6). Coefficients are
  **highest-degree-first** (SDD ruling R3): `x²−4` → `[1, 0, −4]`.
- **Algorithm:** sign-change scan over `[-K, K]` with K the Cauchy bound
  `1 + max|aᵢ/aₙ|` (scan capped at ±1e4) on a 20 000-interval grid; each
  bracket refined by bisection (≤100 halvings or width < 1e-12). Not
  deflation-only — deflation is numerically unstable at high degree
  (research §7).
- **Even-multiplicity limitation:** a pure sign-change scan cannot see
  roots like `(x−1)²` — an even-multiplicity zero is indistinguishable
  from a local minimum touching zero (DFZERO case-4 parallel, S7).
  Mechanism: scan sign changes of the analytic derivative f′, refine to
  an extremum r, include r as a root when `|f(r)| ≤ 1e-8`. This path
  always sets `inconclusive = true` and the UI shows **"roots may be
  approximate"** — the note IS the honest disclosure.
- **`inconclusive` semantics:** true when K > 1e4 (roots beyond the cap
  may exist), a bracket refinement exhausts its iteration budget, the
  derivative path contributes a root, or input is degenerate (empty /
  all-zero coefficients → empty roots). No error variant: the UI's job
  is the note, not a dialog.
- **UI:** Ctrl+P overlay "POLY ROOTS" (reachable from any mode, DC-1
  family), one coefficient line (high-first, space/comma separated),
  Enter computes (closes the panel; the result card is root-level and
  persists across opens), Esc closes; inline "ERR: BAD VALUE" family on
  bad input; ANS/history untouched (D-024 family).
- Closest TI anchor: the Chapter-17 quadratic-formula activity (S1 pp.
  295–296), cited for the "no real roots" framing only ("does not cross
  the x-axis, so it has a complex solution").

Golden anchors (research §7, cited per row; Value 1e-9 policy —
bisection-approximated roots): `[1,0,−4]`→`[−2, 2]`; `[1,0,−1,0]`→
`[−1, 0, 1]`; `[1,0,−7,6]`→`[−3, 1, 2]`; `[1,0,1]`→`[]` (discriminant
−4, not an error); `[1,−2,1]`→`[1]` + inconclusive (double root, no
sign change).

## D-036 — Interaction model: keyboard + mouse/touch in parallel; GUI input layer becomes v0.4 (accepted, 2026-12-21)

User direction (session 05): OxiCalc is **not** a keyboard-driven
calculator. It must support both keyboard and mouse/touch. The TI-84 is
inspiration and reference for the **feature set** only — not the
interaction model. The app needs an on-screen GUI with numbers and
operations; this is critical for the mobile milestone and expected on
desktop as well.

Consequences:

- **Roadmap reordering (user decision):** the on-screen GUI input layer +
  mouse support becomes **v0.4**; matrix mode moves to **v0.5**;
  graphing, packaging, mobile and exact arithmetic shift to v0.6–v0.9.
  The polish carry-overs approved for the matrix milestone move with it.
- Every new UI surface ships dual-input from day one: keyboard shortcut
  **and** mouse/touch-operable on-screen control.
- Keyboard shortcuts remain the fast path; existing keyboard-only paths
  must not regress.
- Amends the "keyboard-first" principle in `AGENTS.md` (UI design
  principles), the v0.1-era "keyboard-driven UI" framing (D-002), and the
  ROADMAP's "lean into the keyboard" intro.

## D-037 — Matrix arithmetic via `nalgebra`, app-level (accepted, 2026-12-20; implementation in v0.5)

For matrix mode (v0.5 after the D-036 reordering), the user chose
**nalgebra** over a hand-rolled in-core matrix module. It will be an
**app-level** dependency (`oxicalc-app`, following the `statrs`
precedent, D-025) so `oxicalc-core` stays dependency-free (D-007/D-008).
The `docs/DEPENDENCIES.md` inventory entry and version pin are recorded
when the manifest changes in v0.5.

## D-038 — Temporary `dead_code` allowance on `History::entry_texts`/`entry_expr` (accepted, 2026-12-21; resolved in v0.4 task 3)

v0.4 GUI-input plan task 2 lands the per-entry history accessors
(`oxicalc-app/src/history.rs`: `entry_texts`, `entry_expr`) before their
consumers exist: task 3 wires both (`refresh_history` fills the
`history-entries` property from `entry_texts`; `on_history_recall` puts
`entry_expr(i)` into the input line via the `history-recall` callback).
`oxicalc-app` is a binary crate, so `pub` items nothing in-crate calls
trip `dead_code` under `-D warnings`. Each method carries a scoped
item-level `#[allow(dead_code)]` with a reason comment (D-026's
scoped-allow style, as for `Lists::clear`): `history.rs` is an existing
live module whose other items all have consumers, so the module-level
allowance of the D-015/D-027–D-031 pattern would suppress future dead
code module-wide. The allowances must be removed in the task 3 commit
that wires the consumers, at which point this entry gains a resolution
status clause per D-015's "resolved in task 9" pattern.

**Resolved:** v0.4 task 3 (2026-12-21) wired both consumers —
`refresh_history` fills the `history-entries` model from `entry_texts`,
and `on_history_recall` puts `entry_expr(i)` into the input line — and
removed both allowances; clippy is green under `-D warnings` without
them.

## D-039 — `SLINT_EMIT_DEBUG_INFO=1` via the build script, debug profile only (accepted, 2026-12-22)

The headless UI tests (`oxicalc-app/src/ui_tests.rs`) drive real pointer
clicks through `i-slint-backend-testing`'s `ElementHandle` API, which
matches elements by id — that requires the element metadata the Slint
compiler emits only when `SLINT_EMIT_DEBUG_INFO=1` is set at build time.
Setting it per-invocation in CI/docs is fragile, so `oxicalc-app/build.rs`
sets it itself, guarded on `PROFILE == "debug"`: release builds ship
without the test scaffolding metadata, debug builds (where the tests run)
get it automatically. No new dependencies; the `unsafe` `set_var` is safe
because a build script runs single-threaded before any runtime threads
exist (edition 2024 makes `set_var` unsafe; the rationale is recorded in
the build script comment). Recorded here because AGENTS.md forbids
`#[allow]`/suppression-style shortcuts without a registry entry — this is
the inverse (adding build metadata, test-only, no suppression).

## D-040 — `History::history_text` is `#[cfg(test)]`, not `#[allow(dead_code)]` (accepted, 2026-12-22)

v0.4 Task 10 replaced the joined-string history rendering with the
per-entry `entry_texts` model (clickable rows, D-f), leaving `history_text`
with no production caller. Task 3's D-038 pattern used a scoped
`#[allow(dead_code)]` for accessors whose consumers landed later; for
`history_text` the consumers never come — the joined format is only
asserted by unit tests (it pins the format `entry_texts` joins into).
Task 10 therefore marked it `#[cfg(test)]` instead of carrying another
allowance: clippy's `-D warnings` dead-code gate stays clean without any
suppression, and the doc comment now says "test-only" so the next reader
does not resurrect a production caller. The `entry_texts` doc comment no
longer intra-doc-links it (the link breaks in non-test builds).

## D-041 — Ruling R4: menu numeric rows edit via a reused CharPad digit pad (accepted, 2026-12-22)

v0.4 Task 11 open question: the mode menu's numeric rows (Max input
length, Max expression depth) were keyboard-only — with the menu open,
digits route to `menu-digit`, but a mouse-only user had no way to type
them. Ruling: show the shared `CharPad` component (D-d, Task 8) inside
the menu overlay while it is open, with `0–9 ⌫ OK` (12 keys, labels
identical to chars), dispatched to the existing callbacks — `⌫` →
`menu-backspace`, `OK` → `menu-confirm`, digits → `menu-digit`. Reusing
CharPad keeps the fifth pad free (no new component, no new callbacks);
dispatching to the existing menu callbacks keeps the keyboard and mouse
paths byte-identical (D-036 dual-input). Digits on enum rows are a
no-op: the Rust `on_menu_digit` handler already ignores digits unless a
numeric edit buffer exists, so the pad mirrors the keyboard routing
exactly instead of duplicating row-type logic in slint. The pad shows
unconditionally while the menu is open (always visible = discoverable;
a hidden-until-editing pad would need a hover/long-press affordance the
TI-84 never had). UI test: `menu_digit_pad_edits_numeric_row` pins the
full pad edit cycle (select → digits → ⌫ → OK → persisted config) and
the enum-row no-op.
