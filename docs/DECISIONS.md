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

**Amended by D-042:** `0^-1` is a divide by zero, a parenthesis left open at
the end closes itself, and a wrong argument count reads `ERR: ARGUMENT`.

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

**Amended by D-043:** the configured limits are clamped on use (1024
characters, 512 levels). Larger values let a long input overflow the stack.

## D-014 — Nested percent (`50%%`) is accepted as repeated /100 (accepted, 2026-12-18)

Review finding M4: the parser applies postfix `%` repeatedly, so `50%%`
evaluates to 0.005. The TI-84's behaviour for repeated percents is not
documented in any citable source found during review, so the behaviour is
kept (simpler than rejecting) and documented in `parser.rs` and here,
flagged for review once a citable reference is available.

## D-015 — Temporary `dead_code` allowance on `oxicalc-app::variables` (resolved)

The code landed before its consumer; the allowance was removed when the
consumer did. No allowance remains in the code base.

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

**Amended by D-042:** `×`, `÷` and `−` are accepted too.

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

**Amended by D-042:** still true for radians. Degrees no longer go through π.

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

**Amended by D-046:** the tests now click elements and press keys instead of
invoking callbacks.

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

**Amended by D-044.** 0.19 was re-evaluated on 2026-12-24 and gives the same
results to the last digit, so the pin stays.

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

**Amended by D-043:** an empty list and a never-stored list are now the same
thing.

## D-027 — Temporary `dead_code` allowance on `oxicalc-app::stats` (resolved)

The code landed before its consumer; the allowance was removed when the
consumer did. No allowance remains in the code base.

## D-028 — Temporary `dead_code` allowance on `oxicalc-app::regression` (resolved)

The code landed before its consumer; the allowance was removed when the
consumer did. No allowance remains in the code base.

## D-029 — Temporary `dead_code` allowance on `oxicalc-app::distributions` (resolved)

The code landed before its consumer; the allowance was removed when the
consumer did. No allowance remains in the code base.

## D-030 — Temporary `dead_code` allowance on `oxicalc-app::finance` (resolved)

The code landed before its consumer; the allowance was removed when the
consumer did. No allowance remains in the code base.

## D-031 — Temporary `dead_code` allowance on `oxicalc-app::solver` (resolved)

The code landed before its consumer; the allowance was removed when the
consumer did. No allowance remains in the code base.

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

**Correction (2026-12-24):** the LnReg result panel labelled the fit
`y=a·ln(x)+b` while reporting the coefficients of `y=a+b·ln(x)`.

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

**Algorithm superseded by D-044.** The bounds rule still holds.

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

**Algorithm superseded by D-044.** The input order and the no-degree-cap rule
still hold. The grid scan lost roots closer together than its step and beyond
±10⁴, and reported points that merely came near zero.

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

## D-038 — Temporary `dead_code` allowance on `History::entry_texts`/`entry_expr` (resolved)

The code landed before its consumer; the allowance was removed when the
consumer did. No allowance remains in the code base.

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

**Amended (2026-12-24):** the build script asks for the metadata through
`CompilerConfiguration::with_debug_info` instead of setting an environment
variable, which needed `unsafe`.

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

**Moot:** the method was removed with D-045.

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

**Superseded by D-045:** every panel, settings included, uses the same keypad.

## D-042 — Engine accuracy and input conveniences (accepted, 2026-12-24)

Review of v0.4, applying D-022 (prefer the most precise form):

- **Degrees reduce exactly** to within 45° before conversion to radians, so
  `cos(90)` and `sin(180)` are 0, `sin(30)` is 0.5 and `tan(90)` is
  `ERR: DOMAIN`. For this, `Domain::call` receives the angle unit: only the
  domain knows how to reduce an angle without loss.
- `n!` and `nPr` carry a compensated product, `nCr` rounds its integer partial
  results, and `nthroot` takes one Newton step (∛64 was 3.9999999999999996).
- `Expr<V>` holds parsed values instead of literal text, so repeated evaluation
  (solver now, graphing later) does not re-parse numbers.
- Parentheses left open at the end close themselves, as on the TI-84; the
  function keys insert an opening one.
- A name multiplies what follows it, `x(x+1)`, except a number: `x2` stays an
  error.
- Errors carry a position and the caret moves there.

## D-043 — One storage type, and limits that are enforced (accepted, 2026-12-24)

`Stored<T>` replaces three copies of load/save code. Changes go through
`update`, which saves by writing a sibling file and renaming it, so a crash
cannot truncate user data. File formats are unchanged. A relative
`XDG_CONFIG_HOME` is ignored, as its specification requires.

## D-044 — Numerical methods (accepted, 2026-12-24)

- **Brent's method** (`math/roots.rs`) is the only bracketing root finder; the
  solver, polynomials and finance had one each. Std only.
- **Solver:** Newton with step halving until f changes sign, then Brent; if
  Newton stalls, a widening search around the guess. A sign change across a
  pole is rejected. Convergence is relative to the size of f at the guess.
- **Polynomials:** roots are isolated between the critical points, found by
  solving the derivative first. This needs no grid, bound or degree cap. A
  repeated root is recognised by a value below the rounding error of
  evaluating it.
- **Quadratic regression** uses orthogonal polynomials of the centred data. The
  normal equations were off by 3 in `c` for x = 2000…2020.
- **Finance** works in log-growth with `ln_1p`/`exp_m1`, and finds negative
  rates.
- **`libm::erfc`** computes the normal CDF: `statrs` is only good to about
  1e-11 there. `libm` was already a transitive dependency. `puruspe` was
  considered in place of `statrs` and rejected: it returns 0 for a binomial CDF
  with n = 10⁶.

## D-045 — Panels are forms; the keypad is data (accepted, 2026-12-24)

Each feature (settings, solver, lists, …) is a `Panel`: a `Form` of text and
choice rows plus a `submit`. `Panels` owns opening, editing and errors, and one
Slint component draws them all. Adding a feature means adding a panel, not a
state machine, a set of callbacks and an overlay.

- Wizards became single forms. Enter goes to the first missing value, then
  submits. Rows act on one click, not two.
- Fields accept expressions, including `ans` and variables.
- The keypad is a list of keys built in `keypad.rs`. Keys that enter text are
  dispatched as key events, so the input line handles caret, selection and undo
  and there is a single input path.
- A single-valued panel result becomes `ans`. This changes the earlier rule
  that panels leave `ans` alone: without it the result had to be retyped.
- One result card is shown at a time, which resolves the clipped keypad after
  a polynomial solve.
- Mode tabs and format chips are always visible, and the theme follows the
  desktop unless set.

## D-046 — UI tests act like a user (accepted, 2026-12-24)

Tests click elements by accessible label and dispatch key events. Tests that
invoked callbacks directly could not notice that the `÷` key entered `*`, or
that a click on an empty area disabled the keyboard.

## D-047 — nalgebra 0.35 with `std` only (accepted, 2026-12-24)

Implements D-037. `default-features = false, features = ["std"]`: matrices of a
chosen size need an allocator, and `std` also provides `f64` arithmetic. The
default `macros` feature is left out. `alloc` + `libm` was rejected because it
routes elementary functions through software.

## D-048 — Matrix mode (accepted, 2026-12-24)

- **Reached by a fifth mode tab, MAT**, like statistics and finance. Its keypad
  row opens two panels: EDIT (Ctrl+G) and MATH (Ctrl+O).
- **Matrices** are `[A]`…`[J]` and `[Ans]`, up to 10×10, kept in
  `matrices.toml`. The limit keeps one text row per matrix row and a result
  readable on a phone screen.
- **Entry** is one text row per matrix row, read by the same list reader as the
  statistics lists, so no grid widget is needed.
- **Results** are shown on the result card as a table that scrolls instead of
  wrapping. Each column is laid out by the view, because the theme's
  `monospace` font does not always resolve to a monospace face. From the
  keyboard, a result too large for the card is read in EDIT under `[Ans]`.
  A matrix result becomes `[Ans]` and can also be stored in `[A]`…`[J]`. A
  determinant becomes `ans`.
- **`A ÷ B` means `A·B⁻¹`** (not `B⁻¹·A`), matching how division reads from
  left to right.
- Complex numbers are not supported.

## D-049 — Matrix numerics (accepted, 2026-12-24)

- Determinant, inverse and division share **one LU factorization** with partial
  pivoting. Inverse is `I ÷ B`.
- **Singular** means the condition number `‖|B⁻¹|·|B|‖∞` reaches `1/(n·ε)`, or
  a pivot is exactly zero. Testing the pivots against their rounding error was
  tried and rejected: it missed up to 3 % of random rank-deficient matrices.
  Row scaling does not change this condition number. The determinant of a
  singular matrix is 0; inverse and division report `ERR: SINGULAR`.
- **RREF** uses Gauss–Jordan elimination with partial pivoting. Entries no larger
  than `max(m, n)·ε·‖A‖∞` count as zero, the default of MATLAB's `rref`. It is
  relative to the whole matrix, so a row that is tiny next to the others reads
  as zero even where the inverse still exists.
- An ill-conditioned but regular matrix is computed without a warning.
- A result that is not finite is `ERR: OVERFLOW`; `inf` and `NaN` are never
  shown or stored.

## D-050 — Plots are drawn with Slint's `Path` (accepted, 2026-12-24)

Ten curves panned over 60 frames, release build, milliseconds per frame for
sampling + preparing + rendering. The GPU renderer (femtovg, Slint's default) ran
on Mesa's CPU driver, so a real GPU only gets faster; "software" is Slint's
fallback renderer.

| Method | Renderer | 400×500 | 1200×700 | 1800×900 |
|---|---|---|---|---|
| `Path`, one point per pixel | femtovg | 4.7 | 10.3 | 16.1 |
| `Path`, simplified to 0.1 px | femtovg | 2.8 | 2.6 | 2.9 |
| `Path`, simplified to 0.1 px | software | 2.9 | 9.6 | 11.5 |
| `tiny-skia` into an image | femtovg | 5.5 | 13.2 | 17.5 |
| own rasterizer into an image | femtovg | 2.3 | 5.9 | 10.3 |
| own rasterizer into an image | software | 2.0 | 5.2 | 9.4 |

- **`Path` with simplified points** is chosen: fastest on the default renderer as
  the window grows, sharp at any scale factor, coloured by the theme, and
  without a new dependency or a rasterizer to maintain.
- **Sampling stays on the UI thread**: ten curves take 0.1–0.6 ms. The most
  expensive formula that fits a row, 2000 characters, takes 4 ms at 400 pixels
  and 15 ms at 1800.
- **Redrawing is pulled, not pushed.** The view reads curves and table cells
  through pure callbacks that depend on a revision number and the size. However
  many drag events arrive, each frame samples once, and an unchanged plot is not
  sampled at all. This needs no timer and no throttling.

## D-051 — Graph mode (accepted, 2026-12-24)

- **A sixth mode tab, GRAPH**, whose display is the plot or the table. Its keypad
  has only graph keys, so the plot gets the room; COMPACT and FULL differ in
  the Y= editor, where functions are typed. The key that leads back to the plot
  reads PLOT, because GRAPH is the mode tab.
- **Y1–Y10** are one form row each with an ON/OFF switch. They may use `ans` and
  the stored variables, which are bound once when something changes, not looked
  up per sample.
- **Two windows.** The stored one is set by WINDOW and STD; panning and zooming
  change only the current view, and RESET returns to the stored one. Dragging
  therefore never writes to disk.
- **No Xscl/Yscl.** Grid lines are spaced 1, 2 or 5 × 10ⁿ from the size on
  screen. A fixed spacing turns into a solid block when zooming out.
- **Trace** moves in round steps of about 1/200 of the window instead of the
  TI-84's one pixel, so it stops at x = 1.3 and not at 1.2765957. `x` values of
  trace and table are the short decimal when one lies within rounding error:
  3 steps of 0.1 are 0.3 (D-022).

## D-052 — Curves break at poles, jumps and domain gaps (accepted, 2026-12-24)

One sample per pixel column, plus bisection where neighbours need a closer look:

- **Steep step** (over 2 px): the half with the larger change is halved again.
  In a continuous function that change shrinks; at a pole or a jump it does not.
  If it never falls to half of its first value, the line breaks there. A fixed
  slope limit was rejected: it cuts steep lines and joins shallow jumps.
- **Defined next to undefined**: the edge of the domain is located, so `sqrt(x)`
  reaches the axis and `ln(x)` runs off the bottom.
- A spike thinner than a pixel with ends at equal height is not seen.

## D-053 — One binary, native packaging tools (accepted, 2026-12-24)

- **One release binary and one staged file tree** (`packaging/stage.sh`) go into
  every package. It is built on Debian 12: the binary needs glibc 2.35, so it
  runs on Ubuntu 22.04, Debian 12, Fedora 36, RHEL 10 and anything newer.
- **Each format is packed with its own standard tool** (`dpkg-deb`, `rpmbuild`,
  `flatpak`, `mksquashfs`), all from Ubuntu's archive. `cargo-deb`,
  `cargo-generate-rpm` and `nfpm` were rejected: each is one more download to
  trust and to pin, to save about 20 lines.
- **Flatpak without `flatpak-builder`**: nothing is compiled, so the SDK
  (over 600 MB) is not needed. The runtime is freedesktop 26.08, supported until
  August 2028. It comes from Flathub, because hosting a copy of 240 MB on Pages
  makes no sense; OxiCalc itself is not on Flathub.
- **AppImage without `appimagetool`**: an AppImage is the project's runtime
  followed by a SquashFS image. Only the runtime is downloaded, pinned by hash.
  It uses the host's X11, Wayland and OpenGL libraries.
- **Libraries loaded at run time** (X11, Wayland, EGL, xkbcommon) are invisible to
  the packaging tools and listed by hand. The tests start the app in containers
  that have nothing else, so a missing one is noticed.
- **The app ID is `io.github.mateusrdp.oxicalc`**, a name we control. The desktop
  file, icon, AppStream file and Flatpak share it, and the window carries it so
  that desktops find the icon.
- **Notices of all linked crates** are collected from their sources and installed,
  as their licences require.
- Only x86-64 is built.

## D-054 — Static repositories on GitHub Pages, one key (accepted, 2026-12-24)

- **The site is rebuilt on every release and holds the newest version only.** Old
  versions stay on GitHub Releases. This needs no branch with binaries in it and
  cannot grow towards the 1 GB limit of Pages.
- **One RSA 4096 key signs everything**: RSA is what every supported apt, rpm and
  flatpak version accepts. It has no passphrase, which would be stored right next
  to it, and does not expire, because users would have to fetch it again.
- **The key is a secret of the `github-pages` environment**, not of the
  repository. The setup limits that environment to `main`, so no other branch
  or pull request can read it.
- **The apt and Flatpak files embed the public key**, so adding a repository is one
  step. Both package managers check it on every update; dnf checks the index and
  the package.
- **The Release workflow creates the tag** with the GitHub Release, after all tests
  and the Pages deployment, so a tag always means a finished release.
- **Pull requests that touch packaging run the same build and tests** with a
  throwaway key. Other pull requests do not, because the optimized build takes
  most of ten minutes.

## D-055 — Slint attribution on the download page (accepted, 2026-12-24)

D-003 takes Slint under its royalty-free licence. That asks for the `AboutSlint`
widget in the app or the Slint badge on a public page near the downloads. The
badge is on the Pages site, so the app needs no About screen.
F-Droid needs the GPL option instead; see `docs/PACKAGING.md`.

## D-056 — Constants are named in braces (accepted, 2026-12-24)

- An expression refers to a constant as `{name}`. Letters alone clash with the
  variables (`c`, `h`, `g`), and an inserted number would join the digits before it.
  Braces also separate a constant from what is typed next, without a space, which
  separates values in lists.
- The core only recognises the braces; names and values are in
  `oxicalc-app/src/constants.rs`. Case matters: `{g}` is gravity, `{G}` is Newton's
  constant.
- Values are CODATA 2022, ISO 2533, IAU and WGS 84. Those that follow from exact
  constants are formulas. Interest and exchange rates are left out: they change.
- **One combo box holds them all**, so π and e are no longer on the keypad. Finance
  mode lists the finance groups, scientific mode the others. A
  constant is known in every mode, so old expressions keep working.
- The list is our own: the one in std-widgets has no groups or search and follows
  the desktop's colours instead of the app's theme. It builds only visible rows.

## D-057 — Canvas and keypad share the window (accepted, 2026-12-24)

- The splitter sets the height of a keypad row (28 to 60 px), not of the keypad, so
  every mode keeps the setting although the number of rows differs. It is saved when
  the drag ends. Dragging past the smallest size folds the keypad away.
- Digits are narrower than the other keys, and the general keys moved next to them:
  two rows fewer in the calculator modes and the panels.
- Each group of keys has its colour (`KeyRole`). Tints keep label contrast at 4.5:1
  or more in both themes.

## D-058 — Three modes: basic, scientific, finance (accepted, 2026-12-24)

Owner's request. Replaces the six mode tabs of D-051 and before.

- **Basic** is the default and has everyday arithmetic only: no functions, constants
  or number formats.
- **Scientific** holds everything for science and engineering. Statistics, matrices
  and graphs are its topics (`Topic`), next to the calculator, which now always shows
  every function key. Shortcuts of all topics work in all of them but the graph,
  where the plot has the keyboard. Settings with an old mode name open it.
- **Finance** has no scientific tools. Basic and finance always write plain decimals,
  because the switches for fractions and exponents are in scientific mode.
- A mode decides what is offered, not what can be typed: `sin(30)` still works in
  basic mode, so the history stays usable everywhere.
- **The memory is the variable `m`** (M+, M−, MR, MC). It needs no store of its own,
  survives a restart and can be used in scientific mode.

## D-059 — Finance tools for accounting (accepted, 2026-12-24)

- Added: amortization schedule, NPV/IRR/payback, depreciation (straight line,
  declining balance, sum of years), margin, markup and tax. Tested against the
  published examples of Excel's NPV, IRR, CUMIPMT, CUMPRINC, SLN, SYD and DDB.
- The first flow of NPV happens now and is not discounted, unlike in Excel.
- Declining balance stops at the salvage value and does not switch to straight line.
- Amounts are shown to the cent but not rounded in between, so a schedule can differ
  by a cent from a bank's that rounds every payment.
- Flows that change sign more than once can have several IRRs; the one closest to
  zero is shown.

## D-060 — Mobile entry points around one library (accepted, 2026-12-24)

- **`oxicalc-app` is a library with a thin binary.** The desktop and iOS run the
  binary. Android loads a shared library instead, so `oxicalc-android` is a crate of
  its own with nothing but `android_main`. Making the app itself a `cdylib` was
  rejected: every desktop build would link it a second time.
- **The caller passes the directory for state files.** Android names it at run time;
  everywhere else `config_dir` derives it. On iOS that is the app's own `Library/
  Application Support`.
- **Slint's `backend-android-activity-06`** with Android's `NativeActivity`: no Java
  or Kotlin of ours. It needs Android 8 (API 26).

## D-061 — The APK is packed with the SDK's own tools (accepted, 2026-12-24)

- `packaging/apk.sh` calls `cargo`, `aapt2`, `zipalign` and nothing else. Gradle,
  `cargo-apk`, `cargo-ndk` and `xbuild` were rejected like the desktop's packing
  helpers (D-053): without Java code or libraries they only add downloads.
- **NDK r30**, because Slint's Skia binaries need its C++ library.
- **arm64 only in the release.** Phones sold in recent years have it, and a second
  architecture would double the download; old 32-bit phones are left out. The emulator test builds x86-64.
- **`versionCode` is `major × 10000 + minor × 100 + patch`**, computed from the version
  in `Cargo.toml`.
- **A key of its own, as unencrypted PEM** in the secret `ANDROID_KEY`, for the reason
  given in D-054. Packages are built unsigned and signed in the publishing job, so
  pull requests never come near it.

## D-062 — iOS is a hand-written Xcode project (accepted, 2026-12-24)

- `ios/OxiCalc.xcodeproj` has one script phase, which runs cargo and puts the binary
  into the app. Slint's guide generates the project with XcodeGen; ours is short
  enough to keep, and Xcode opens it without another tool.
- Its version comes from `Cargo.toml`, written into the built `Info.plist`.
- **No App Store and no signed build**: both need a paid Apple developer account.
  CI builds and tests for the simulator. Own devices need Xcode and an Apple ID.

## D-063 — Touch layout (accepted, 2026-12-24)

- **One view.** `Theme.touch` is on for Android and iOS and raises every control to
  44 px, with less margin around it. The desktop's layout does not change.
- **Digit keys are 1.3 times as wide as their neighbours**, on every system (owner's
  request, because they are typed most). This replaces the narrow digits of D-057.
- **On its side, a phone shows the keypad next to the canvas.** Folding it gives the
  canvas the whole width.
- **Screens under 700 px of height leave out the number format row**, which SETUP has
  too. On the smallest supported size, 360×640, the scientific keys still get 39 px,
  and 33×31 px on its side.
- **The system's keyboard never opens.** It would cover the keypad, which can type
  everything the calculator reads. Slint asks for it when an editable line gets the
  focus, so the line is read-only except while a key arrives. Attached keyboards work.
  The price is that text cannot be pasted on a phone.
- **The search in the constants has letter keys**, on the desktop too, where it needed
  the keyboard before.
- **A pinch zooms around the point between the fingers** and moves the plot with it.
- The back gesture closes what is open and otherwise leaves the app.

## D-064 — Android is released through GitHub and Obtainium; F-Droid waits (accepted, 2026-12-24)

Owner's instruction: no F-Droid work that stands in the way of a release.

- **Obtainium** installs and updates from the APK on the GitHub Release. It needs
  nothing from us but one APK per release and the same key each time.
- **F-Droid is not possible as things are.** Slint draws with Skia on Android, and
  `skia-bindings` downloads that library ready-built, which F-Droid forbids. Compiling
  it there (`FORCE_SKIA_BUILD=1`) is untested. The owner has not confirmed Slint under
  the GPL either (D-055).
- The descriptions and images F-Droid reads are in `fastlane/metadata`; there is no
  build recipe.

## D-065 — Symbols instead of words on the keypad (accepted, 2026-12-24)

Owner's request, for every system.

- Keys, tabs and the panels' close button show a symbol where one is known or can be
  drawn. What has none stays short: `sin`, `nCr`, `ans`, `AC`, `NPV`.
- **The word stays the key's name.** Screen readers read it, tests press keys by it, and
  a tooltip shows it on the desktop, so the symbols need not be guessed there.
- `symbol` in `keypad.rs` is the only table for the keys. Symbols that Android's fonts
  lack are drawn as paths (`symbols.slint`) instead of adding a font to the app.

## D-066 — Exact numbers are our own code (accepted, 2026-12-24)

`oxicalc-core` gets its own integers and fractions of any size (`exact/`), and stays
without dependencies (D-007, D-008). Compared on the same machine:

| | `num-rational` 0.4 | `rug` 1 (GMP) | own code |
|---|---|---|---|
| 1/3 + 5/7 | 221 ns | 70 ns | 21 ns |
| gcd of two 10 000-bit numbers | 587 µs | 76 µs | 96 µs |
| Added to a stripped program | 86 KB | 329 KB | 30 KB |
| Android and iOS | plain Rust | C build of GMP; cross-compiling is untested and needs the feature `force-cross` | plain Rust |

- Everyday fractions decide how fast the calculator feels. Values up to 64 bits are
  held inline, without the heap; both crates allocate for each of them.
- Reducing fractions is the slowest step with large numbers, hence Lehmer's gcd.
  Multiplication and division are the schoolbook ones: at the size limit the faster
  algorithms gain little.
- Larger ones are boxed. That keeps a value at 40 bytes, which halved the time above
  and the stack that the longest lines need.
- The price is about 600 lines to maintain. They agreed with `num-bigint` in 400 000
  rounds of random operations, biased towards the limbs that cause carries.

## D-067 — The exact domain, and its limits (accepted, 2026-12-24)

- **The `Domain` trait did not change** (D-008): tokenizer, parser and evaluator are as
  they were. It already owned the angle unit (D-042), which exact angles need. Only
  `evaluate` became generic.
- **A value is a fraction, a multiple of π, or a float.** What is not rational is
  computed by the float domain from the nearest floats, so it is what it was before.
- **The input line is exact, repeated evaluation is not.** Graphs, the equation solver,
  statistics, matrices and finance keep using floats. Their speed did not change.
- **Sine, cosine and tangent are exact** where they are rational: by Niven's theorem
  only at multiples of 15°, where they are 0, ±1/2 or ±1. So are their inverses.
- **At most 10 000 bits**, about 3000 digits, so that 1000! fits. Beyond it, results
  are floats. Powers are refused by their size before they are computed. The slowest line
  of 1024 characters found takes 0.1 s on a desktop.
- `(-8)^(1/3)` stays non-real, as for floats; `nthroot(3,-8)` is −2.

## D-068 — How exact results are shown (accepted, 2026-12-24)

- **In fraction format, a fraction means exact and a decimal means rounded.** The
  approximation of D-016 no longer applies to the input line: e was 1084483/398959 and
  is 2.718281828 again. Panels still use it, because their results are floats.
- Results over 400 digits are decimals. Others are complete in the history, where they
  wrap, and cut off in the result line.
- Constants in braces are floats, because most are measured. π is exact.
- **Two keys:** `π`, and `a/b` ("EXACT"), which switches between exact and decimal.
  Phones need it most: the row with that switch is hidden on small screens (D-063).
- The history keeps the text of its results. It was written again with every key press,
  which long exact numbers would make noticeable.

## D-069 — Factoring and roots in radicals (accepted, 2026-12-24)

- **Zassenhaus' method**, complete for every polynomial within the limits: degree 40 and
  512 bits per coefficient. Kronecker's method is shorter but hopeless above degree 8 or
  so; the lattice methods only pay at much higher degrees. It agreed with SymPy on 1 469
  random products. The slowest case found takes 0.2 s, for 3000 characters of
  coefficients.
- **Roots are taken from the factors.** Each is simple there, so repeated roots are exact
  now, which floats limit to half the digits (D-044).
- **Radicals:** always for degree 2; Cardano for cubics with one real root; Ferrari for
  quartics whose resolvent has a rational root. Three irrational roots of a cubic cannot
  be written with real radicals, and nested cube roots would help nobody. Those, higher
  degrees and forms over 60 characters are decimals, marked with ≈.
- Real roots only, as before. With irrational coefficients, or beyond the limits, the
  numerical method of D-044 is used.

## D-070 — Exact variables in the file (accepted, 2026-12-24)

`variables.toml` holds whole numbers as `42`, other exact ones as text such as `"2/3"` or
`"5π/6"`, and floats as before. The text is an expression, read by the engine itself.
Files of earlier versions load unchanged. v0.8 cannot read a file with such text and
would start with empty variables.

## D-071 — Exact square roots: sums of up to four terms (accepted, 2026-12-24)

A new kind of exact number is a sum of whole multiples of square roots over a common
denominator, such as `(1+√5)/2` or `√2+√3`. Compared with `a+b√d`, one root per number:

| | one root | sums |
|---|---|---|
| Add / multiply / divide `(1+√5)/2` | 50 / 162 / 335 ns | 127 / 167 / 518 ns |
| Size of a value | 40 bytes, boxed | 40 bytes, boxed |
| √2+√3, sin 15°, tan 7.5° | floats | exact |

- Sums cost next to nothing more, against about 600 ns for a whole input line.
- **Four terms** are what two different roots need: 1, √a, √b, √ab. Calculating with any
  two roots never leaves the form, and every tangent in D-072 fits. One more root, a cube
  root or a nested one gives a float, rounded once from the exact value where possible.
- **Limits:** 1000 bits per coefficient, about 300 digits, and 64 bits under a root. A
  division gives up when the divisor grows beyond 4000 bits. The slowest line of 1024
  characters with roots takes 0.08 s, less than the 0.09 s of `nCr` in v0.9.
- Squares of primes below 1000 are taken out of a root. A larger one can stay under it,
  as `√(1009²·1013)`: right, only less simple. Roots that differ by such a square are
  still recognized as the same.
- `radicals.rs` uses this type (`Surd`) instead of its own.
- The `Domain` trait did not change.
- 60 000 random expressions agreed with mpmath at 120 digits, and every conversion to a
  float was the nearest one.

## D-072 — Which trigonometric values are exact (accepted, 2026-12-24)

- Sines and cosines at multiples of 15° and at those of 18° where they need no nested
  root (sin 18°, sin 54°, cos 36°, cos 72°); tangents at multiples of 7.5°. Their
  inverses are the same tables read backwards.
- **That is all there are** at rational degrees: a number is a sum of square roots only if
  applying any automorphism of its field twice leaves it as it is. Checked for all
  fractions of a turn with denominators up to 720.
- Replaces the rule of D-067, which knew the rational values only.

## D-073 — Signs, order and rounding without floats (accepted, 2026-12-24)

- abs, int, round, min and max enclose an irrational number between two integers over a
  power of two, and double the precision until both ends give the same answer. That ends,
  because the terms are linearly independent, so a sum is zero only if it has no terms.
- The same gives the nearest float, so nothing is lost where terms cancel.
- π takes part: `min(π, 3.14159265358979323847)` is right now, and `int(10^30π)` is exact.
  Its digits come from Machin's formula and are kept, because computing them takes longer
  than using them.

## D-074 — `√` in expressions and files (accepted, 2026-12-24)

- The engine reads `√` as a prefix operator that binds tighter than `^`, as its bar would
  end there: `√2^2` is 2, `√4!` is √24, `2√2/3` is (2√2)/3. So every exact result can be
  typed, copied and stored as it is shown. Writing `sqrt(2)` in the files only would have
  meant a second way to write numbers.
- **`variables.toml`** holds such numbers as text, as in D-070. v0.8 and v0.9 cannot read
  them and start with empty variables.
- **`matrices.toml`** uses the same entries: `1`, `"1/2"`, `0.5`. Files of v0.8 and v0.9
  load unchanged; their entries are floats and stay floats until they are typed again.
  Older versions read whole numbers and floats, but reject a file with text in it and
  start with empty matrices. They overwrite it when a matrix is saved.

## D-075 — Exact matrices (accepted, 2026-12-24)

Extends D-037 and D-049, which now apply to matrices with a float in them.

- **Entries may hold square roots** and multiples of π, not only fractions. Rotations and
  symmetric matrices need them, and it costs one elimination of 40 lines over the exact
  domain.
- **Fractions are eliminated in whole numbers** (Bareiss): every entry is a minor of the
  matrix, so nothing has to be reduced on the way. That is about five times faster than
  fractions, and the size of the numbers is known.
- **Singular means determinant 0**, and RREF has no tolerance.
- One float entry makes a result float, by nalgebra, with the rules of D-049. So does a
  result that is not exact, or beyond the limits: entries of 1330 bits, about 400 digits
  and the longest shown in full, and 10 000 bits on the way.
- Slowest 10×10 cases found, on a desktop: inverse 30 ms, RREF 6 ms, product 7 ms. With
  1-digit entries of the form a+b√2 the inverse takes 1.4 ms.
- An entry holds either kind of number, so a float matrix is converted for nalgebra and
  back. That adds 0.5 to 1.2 µs to an operation on a 10×10 one. Keeping float matrices in
  a type of their own would save it, but lose the exact entries of mixed ones.
- 4000 random matrices up to 8×8 agreed with SymPy, about a quarter of them with
  roots.

## D-076 — How exact matrices are shown (accepted, 2026-12-24)

- The rule of D-068 holds for matrices too: a fraction is exact, a decimal is rounded.
- In a table, an exact entry of more than 20 characters is a decimal marked with ≈, so
  that two columns fit on a small phone. EDIT shows it in full, and so does the card of a
  determinant.
- The card keeps its values, so the a/b key switches it.
- The editor keeps the entries that were not edited. A float would otherwise turn into
  the decimal fraction that it is shown as.

## D-077 — One row for modes, topics and setup (accepted, 2026-12-25)

Owner's request: they are not needed often, so they should not be larger than the
keypad's keys.

- Eight equal places in one row: three modes, four topics, setup. The topics' places stay
  empty in basic and finance mode, so no button moves when the mode changes.
- 36 px high on phones instead of the 44 of D-063, 28 on desktops. The number format row
  below has the same height. On the smallest phone a button is 39 px wide, and 33 on its
  side, like the keypad's keys there.
- That leaves 58 px more to the display and the keypad in scientific mode on phones.

## D-078 — The manual is a page on GitHub, opened from Setup (accepted, 2026-12-25)

- **`docs/manual`, in Markdown.** GitHub shows it without a build step or a site to publish. The
  link in the app leads to `main`, which has the manual of the latest release.
- **`webbrowser` opens it**, as a direct dependency of `oxicalc-app`. Slint's own
  `Platform.open-url` was considered first: it needs no Rust code, but Slint 1.19 does not
  implement it on Android, where it always fails. Its desktop and iOS backend calls the same
  crate, so nothing new is linked there; `Cargo.lock` gained no package.
- **A link is a kind of form row** (`Field::link`), so it is reached by keyboard and touch like the
  others. Enter on it opens the page and leaves the panel open. If no browser is found, the
  panel shows the address.
- A copy of the manual inside the app was rejected: 5 MB of pictures and a viewer to write.

## D-079 — The manual's examples are UI tests (accepted, 2026-12-25)

- `ui_tests/manual.rs` works through every example in the real window and checks the results, so
  the manual fails CI when the app changes.
- With `OXICALC_SCREENSHOTS` set, the same tests draw the pictures, with the software renderer of
  `i-slint-backend-testing` (feature `renderer-software`). Xvfb and injected key presses were used
  before for single pictures; they need waiting times and cannot click a key by its name.
- `png` writes them. It is a dev-dependency that Slint already brings along.

## D-080 — Complex results are a setting (accepted, 2026-12-25)

- SETUP has "Complex results": off (the default), a+bi, r∠θ. It is `complex_results` in
  `config.toml`; files without it load as off.
- **It holds in every mode**, like the angle unit. The keys for complex numbers are only in
  the calculator topic; basic and finance mode have no keys that need explaining (D-058).
- **On, `i` is the imaginary unit.** A variable `i` stays in the file but cannot be read,
  stored or recalled. In graphs and the solver, which are real, `i` is then undefined rather
  than something else than on the input line.
- **Off, a complex value left in a variable, the memory or `ans` is refused** with ERR:
  NONREAL ANS. It is still shown, and can be stored, so nothing is lost.
- `conj`, `real`, `imag` and `arg` work on real numbers in every setting and in graphs. They
  were unknown names before, so no input changes its meaning. Offering them only sometimes
  would have needed a list of functions per domain.
- The result line now follows changes made in SETUP, as it did for the header's buttons.
  The history always had.

## D-081 — Complex numbers are pairs of real `Number`s (accepted, 2026-12-25)

- **`Number::Complex`, boxed**, so a value keeps its 40 bytes. Each part is exact or a float
  on its own. The alternative, one kind for both parts, would turn 1/2+0.7i into decimals.
- **An exact zero is nothing**, not a number that was rounded: times a float it is 0, plus a
  float it is that float. Otherwise `i·e` would have a real part of 0.0, and 1/2+0.7i would
  lose its 1/2 when it is read back.
- **`ComplexDomain` asks the operands, not the result**, whether `ExactDomain` can answer:
  the square root of a negative number, the logarithm of one, and so on. Trying first, as
  planned, is not safe: floats round √(−10⁻⁴⁰⁰) to 0 and (−10⁴⁰⁰)^½ to infinity.
- **Overflow of one part is an overflow of the number**, so no part is ever NaN.
- **`ExactDomain` and `FloatDomain` refuse a complex operand** with the new error `NonReal`.
  NaN alone was not enough: `min(NaN, 1)` is 1 and `NaN^0` is 1. Functions for graphs are
  checked for complex variables when they are parsed.
- **`Domain::imaginary_unit`** returns `None` by default; the parser then leaves `i` alone.
- **Cost for real numbers:** 0.5 % more instructions in the exact domain and none in the
  float one (callgrind). The difference in time is below what the benchmark can tell.

## D-082 — Principal values and their formulas (accepted, 2026-12-25)

- **Cuts and sides are Mathematica's**, which mpmath, DLMF and the TI-84 share: on a cut, a
  function continues from the side reached counter-clockwise around its end. There are no
  signed zeros, so the sides cannot be told apart by −0.
- **Powers** with whole exponents use repeated squaring, half ones the square root first;
  both stay exact. Others use the polar form, where the angle is an exact multiple of π if
  the tables know it: (−8)^⅓ = 1+√3i.
- **e is the float nearest to it.** A complex power of exactly that float is taken as `exp`,
  which makes `e^(i*pi)` −1. An exact kind for e would have touched every operation for the
  sake of this one.
- **asin, acos and atan** use Kahan's formulas (1987) on floats, tan a form without overflow,
  and ln|z| near 1 `ln_1p` of |z|²−1.
- **Trigonometric functions use the angle unit for both parts**, so that a function and its
  inverse undo each other. `exp`, `ln` and powers are always in radians.
- `atan(±i)` is ERR: DOMAIN, like `ln(0)`. `arg(0)` is 0, as in Mathematica.
- `nthroot` with an odd index keeps the real root of a negative number.
- **Checked** against mpmath at 300 bits: 45 000 random expressions, in both angle units. The
  only differences were points on a cut, where mpmath rounds π to one side and this does not,
  and expressions that contain an infinity.

## D-083 — Long exact numbers are faster (accepted, 2026-12-25)

Looking for the slowest complex line turned up real ones that took up to 2.2 s: `√s+` or
`a*p+`, repeated, with variables near the limits. Both causes are fixed for all domains:

- Converting a long sum of roots to a float took the root of every whole coefficient. The
  leading 192 bits decide it, unless much cancels; then the old way follows. The float is the
  same.
- Taking a prime out of 3^6300 divided 6300 times. It now takes 32 at a time.

The slowest line of 1024 characters found takes 0.3 s with complex numbers and 0.22 s with
real ones on two cloud cores, with variables made for the purpose. At the default length of
256 characters it is a quarter of that.

## D-084 — How complex numbers are written (accepted, 2026-12-25)

- **As by hand:** `3+4i`, `-i`, `1/2+√3i/2`, `(1+√5)i/2`. The engine reads all of it with the
  existing rules, because `i` is a name and names multiply.
- **Each part follows the a/b key and the number format on its own**, so 1/3+2.718281828i can
  be seen: the first part is exact, the second is not (D-068).
- **r∠θ only exists on the screen.** In degrees the angle has a °. Real numbers stay as they
  are. Should r be too large for a float, a+bi is shown.
- **In files, complex numbers are text**, `"3+4i"`. Floats in them always have a point or an
  exponent, and reading takes such numbers as floats, which is already the rule for numbers
  outside of quotes. Without it 0.1i would come back as an exact 1/10. This is
  `Number::from_str`, next to `Display`. No text written by earlier versions has a point.
- **Keys:** `i`, z*, arg, Re and Im join the three rows of functions while the setting is on.
  Eight keys in a row are 33 px wide on the smallest phone on its side, the width of the
  header's buttons there (D-077). A row of their own would have pushed the keys below the
  31 px height that D-063 allows.

## D-085 — Complex roots of polynomials (accepted, 2026-12-25)

Replaces "real roots only" of D-035 and D-069 while complex results are on.

- **Quadratic factors** are solved by the formula in `ComplexDomain`, also with coefficients
  such as √2.
- **Higher ones** numerically, with the method of Aberth and Ehrlich and Bini's starting points:
  all roots at once, 150 lines. The eigenvalues of nalgebra were the alternative; they lose
  digits when the coefficients differ much in size, and their iteration has no limit by default.
- Roots are taken from the factors, so each is simple. On 1500 random polynomials up to
  degree 30 the largest error was 1.1·10⁻¹⁴, relative to mpmath.
- Repeated roots of polynomials that cannot be factored have fewer digits and are marked, as
  the real ones are. Two copies are recognized by the point between them being a root, too.
- **Degree 200 is the limit**, about 5 ms. The card says so above it.
- The complex floats are nalgebra's, which is there anyway.

## D-086 — `deriv` and `integral` are a node of their own (accepted, 2026-12-25)

- **`Expr::Calculus`**, boxed, so the other nodes keep their size: a function (a body and the name
  of its variable) and an operation (a derivative with order and place, or an integral with its
  limits). `Domain::calculus` gets the node; `Domain::call` still only sees values.
- **The name is bound in the body only.** `bind` and `check_variables` skip it there, and
  evaluating looks names up from the inside out: in `integral(x,x,0,x)` the limit is the outer x.
  Any variable name will do, but no constant and not `i` while it is the imaginary unit.
- **Mistakes are syntax errors with a place**, not `ERR: ARGUMENT`: the second argument is a name
  and no value, so the caret can go to it. The order has to be written as `1` or `2`.
- **`Domain::Constant`** is new: what a tree holds. It is the value itself except in `Dual`, which
  evaluates the tree of the domain below it without copying it.
- `eval` takes a `Scope`: angle unit, variables and effort. An ordinary graph takes 6 to 12 % fewer
  instructions per value than in v0.11, because calls with two arguments left the evaluator's
  frame. Exact lines take the same, within 0.5 % (callgrind).

## D-087 — Derivatives by dual numbers (accepted, 2026-12-25)

- **`Dual<D>`** carries a slope along and works with the operations of `D`, so slopes are exact
  where the domain is. `Dual<Dual<D>>` gives the second derivative; formulas of its own would have
  been a second set to test. Three new functions of `Domain` are enough: `constant`, `integer` and
  `sign`.
- **A slope that is missing** means "does not depend on the variable". Counting it as 0 would
  refuse `x*5!`, and calculate more.
- **`Dual` does not calculate derivatives**, or its type would contain itself. A derivative or an
  integral inside of one is evaluated by `D` if it does not depend on the variable, and is
  ERR: NESTED DERIVATIVE otherwise. That includes derivatives of integrals (out of scope).
- **Per degree** in degrees: `deriv(sin(x),x,0)` is π/180. The function is the one that is typed.
- **Cost:** 1.2 µs instead of 0.6 for an exact line, 1.9 for the second derivative. The slowest
  line of 1024 characters found takes 0.22 s, less than the slowest without a derivative (D-083).

## D-088 — No slope is an error (accepted, 2026-12-25)

- ERR: NO DERIVATIVE at 0 for `abs` and `arg`, at whole numbers for `int`, halfway for `round`,
  where both are equal for `min` and `max`, and wherever the function has a value and the rule
  fails, as at the vertical tangent of √x. If the function has no value, its own error is shown.
- Between their jumps, `int` and `round` are constant, and so is their slope of 0.
- `n!`, nPr and nCr of the variable have no derivative. The gamma function would be one, but they
  are only defined for whole numbers here.
- **The parts decide, not the whole.** x·|x| at 0 is refused although it has a slope. Telling such
  cases apart needs limits, and a guess is worse than an error.
- At the end of the domain a value counts if the rule gives one: `deriv(x^1.5,x,0)` is 0.

## D-089 — Both are real (accepted, 2026-12-25)

With complex results on, everything inside of the body is calculated in `ExactDomain`, and a complex
number on the way is ERR: NONREAL ANS. Only the place and the limits may be calculated with complex
numbers. A complex derivative does not exist for `abs`, `conj`, `real`, `imag` and `arg`, and an
integral between complex limits needs a path. `deriv(sqrt(x),x,-1)` therefore stays an error.

## D-090 — Integrals: Gauss–Kronrod with a substitution (accepted, 2026-12-25)

- **10 and 21 points with QUADPACK's error estimate**, on floats. All parts with more than the
  average of the allowed error are halved in one round, which needs no priority queue.
- **x = a + (b−a)·s²(3−s)/4** flattens both ends (Kahan's method for the HP-34C). ∫ 1/√x takes one
  round; without it 66. Polynomials up to degree 9 are still exact.
- **A point without a value** ends two new parts, with the substitution on both sides. sin(x)/x
  and 1/√|x| across 0 work. More than ten such points mean that the function is not defined.
- **Accepted** when the error is below 10⁻¹¹ of ∫|f|. Relative to the result, ∫ sin over a period
  could never be. A result below 10⁻¹⁵ of ∫|f| is 0, for it has no correct digit.
- **Refused** (ERR: NO CONVERGENCE) after 200 rounds, 2000 parts, or where a part is only 100 steps
  between floats wide.
- **Found by comparing with mpmath**, both wrong without an error at first, and both in QUADPACK's
  method too: a jump just inside the end of a part, which no point sees (∫ of a step was off by
  10⁻⁶), and a pole, which becomes a staircase and looks converged (∫ 1/x⁴ across 0 was 10⁴⁸). The
  first is caught by comparing the ends with the polynomial through the points, the second by the
  limit on the width.
- **Known limits:** a peak much narrower than the interval can be missed, and 1/√|x−1/3| across 1/3
  is refused, because no float is close enough to 1/3.

## D-091 — Work is counted (accepted, 2026-12-25)

- **`Effort`** is a number of steps, shared by everything that is calculated together: a command,
  a whole panel, a whole solution. Each value of a function costs what its tree does, with more for
  powers, factorials and nCr. A clock would give results that depend on the device.
- **Input line and panels:** 50 million steps, 0.2 s on a cloud core. The app renews it with every
  command.
- **Plots:** 24 million steps for all curves and a relative error of 10⁻⁶. Each column of pixels
  gets the same share of two thirds; what is between columns gets the rest. All columns are sampled
  before looking between them. With one budget for all, the left half of `integral(1/t,t,1,x)`,
  which diverges, left nothing for ln x on the right.
- **Trace and table:** 250 000 steps and full precision for each number, less in a large table.
- What does not converge is a gap in the curve, a message on the plot, and *no convergence* in trace
  and table. *undefined* would be wrong for an integral that only takes too long.
- **Measured:** ten curves of four nested integrals at 1800 pixels take 0.09 s, their table less
  than 0.2 s.

## D-092 — Slope and area in trace (accepted, 2026-12-25)

- **dy/dx is shown whenever trace is on.** It costs a microsecond and needs no key.
- **One key, ∫ or A**, starts the area at the cursor; moving the cursor changes it, on touch by
  tapping. Limits typed into a panel, as on the TI-84, would have been a second way to do what
  `integral` does.
- The number is the integral from left to right, negative below the axis. Its name on the plot is
  *area*, which more people know; the manual says how to leave the signs out.
- The text is on the plot, not above it. A third line there would move the curve under the finger.
- **Keys:** d/dx and ∫ join the rows of functions and `x` the bottom row, which had none although
  both need it; = is narrower for it. With complex results on, 10ˣ gives up its place: 24 keys fit
  three rows of the smallest phone, and it is three keys to type.

## D-093 — The height of a tree is limited (accepted, 2026-12-25)

- Evaluating recurses along flat chains too. A panel row of 8192 characters, `1+1+1…`, needed 3 MB
  of stack, and iOS gives the main thread 1 MB. A tree may now be 1024 levels high, enough for the
  longest input line, and a function in a derivative or an integral 512, because slopes of slopes
  are four values.
- The parser keeps the height of the last tree in one field. The deepest inputs take 0.5 MB.

## D-094 — Surfaces are drawn by our own renderer into an `Image` (accepted, 2026-12-25)

Milliseconds per frame for handing a picture over, on two cloud cores. "Empty" is the same window
without a picture, so the difference is the hand-over. femtovg, the default, ran on Mesa's CPU
driver, so a real GPU only gets faster. Each frame was asked for as soon as the last one was shown.

| | Renderer | 400×500 | 1200×700 | 1800×900 |
|---|---|---|---|---|
| Empty | software | 0.1 | 0.5 | 1.0 |
| RGBA, new buffer each time | software | 0.8 | 3.0 | 5.8 |
| RGBA, two buffers in turns | software | 0.7 | 2.5 | 4.9 |
| RGB | software | 0.4 | 1.4 | 2.6 |
| Empty | femtovg | 1.0 | 2.9 | 5.4 |
| RGBA, new buffer each time | femtovg | 1.5 | 6.1 | 11.6 |
| RGBA, two buffers in turns | femtovg | 1.4 | 6.0 | 10.7 |
| RGB | femtovg | 1.8 | 7.1 | 14.0 |

Drawing 64×64 cells of 10·sin(r)/r on the same cores takes 0.7, 1.3 and 1.8 ms, and four such
surfaces 2.6, 3.9 and 5.1 ms.

- **On a real phone it could not be measured**: there is none here, and the emulators' times say
  nothing about one. A phone's plot has about 1080×900 pixels, a little more than 1200×700.
- **RGBA in two buffers that take turns.** The window still holds one while the next is drawn. RGB is
  faster with the software renderer only and would need the box and its colours in the picture.
- **No reduced quality while turning.** Four ordinary surfaces with the hand-over stay below 16 ms
  even at 1800×900 without a GPU. Four with walls everywhere do not: tan(x)+y takes 14 ms there and
  4·sin(5x)·cos(5y) 21 ms, plus the hand-over. Switching to a coarser picture would need to know when a gesture has ended, and the
  surface would jump then.
- **At most 1.62 million pixels**, which are 1800×900. Slint enlarges the picture of a larger plot.
- **Each core draws a band of rows**, with threads from the standard library. That halves the time
  on two cores. Bands share nothing, so there is nothing to lock.
- **One sample per pixel.** Outlines are not smoothed. The lines on a surface are, because each
  pixel knows its distance to the next one. Four samples would take three times as long.
- **Parallel projection**: depth, brightness and place are linear over a triangle, and lengths can
  be compared anywhere.
- **The box is a `Path` behind the picture and its numbers are `Text`**: sharp, and in the colours of
  the theme. Only its three far sides have lines, so none can be in front of a surface.
- As for curves, the picture is asked for when a frame is drawn (D-050), without a timer.

## D-095 — 3D has functions of its own (accepted, 2026-12-25)

- **Z1–Z4 in an editor of their own**, with `x` and `y` open. `Model::function` gets the names that stay
  open; in Y= that is still only `x`, and `y` the variable it has always been.
- **A key 3D, and 2D there**, or `3` and `2` on the keyboard. A fifth topic would not have fit the
  header's row (D-077), and one key that toggles would not say what it leads to.
- **A window of its own**, x, y and z from −10 to 10. Zooming scales all three.
- **`graph.toml`** gets `view` (`"2d"` or `"3d"`), `[[surfaces]]` and `[space]`. All of them may be missing, so
  files of v0.12 load unchanged. As in 2D, the view reached by turning and zooming is not saved.
- 3D has no table and no area; their keys are left out, and their shortcuts do nothing.

## D-096 — Surfaces end at poles, jumps, gaps and the box (accepted, 2026-12-25)

- **64×64 cells.** Along each edge between two corners, the rules of D-052 apply: a change that does
  not shrink with the distance is a break, and where one side has no value, the end of the domain is
  located. 20 halvings are enough, because a cell is ten pixels wide and not one.
- **The top and the bottom of the box are ends too.** They are located on the function and not on the
  triangle, which would make the opening around a pole jagged.
- **One rule for every cell:** go around it, collect the points in the box, start a new piece at
  every break. Whatever pieces come out are convex, so no table of cases is needed.
- A hole of a single point, as in sin(r)/r, cannot be seen.
- **Not noticed:** what fits between the corners, and jumps lower than 2.7 % of the box.
- **Tested** against areas known by hand: the ground that a dome, a bowl, a wall and the space
  between poles cover.

## D-097 — Work is shared over the grid (accepted, 2026-12-25)

- As in D-091, all surfaces share 24 million steps. Every corner may take the same part of two
  thirds, all corners come first, and what is left is for looking between them. When that is used up,
  the surface gets coarser edges and not holes.
- **Every value counts, not only integrals.** Curves have up to 1800 values each and a surface up to
  100 000. `Expr::steps` in the engine says what one takes.
- **A function too long for 64×64 cells gets fewer**, down to 4×4.
- **Measured:** four surfaces of nested integrals that never converge are sampled in 0.05 s, and four
  rows full of 999nCr499, the slowest that fits, in 0.15 s. Turning them does not sample again.

## D-098 — Turning, trace and gestures in 3D (accepted, 2026-12-25)

- **One finger or the mouse turns**, half a turn per width. The front of the plot follows. The z axis
  stays upright, and the tilt ends at 90 degrees above and below.
- **Two fingers only zoom**, around the trace cursor or the middle. The box fills the plot, so there is
  no other place to zoom at. A tap is told from a drag and a pinch by the same code as in 2D.
- **A tap traces the surface that is seen there**, and does nothing beside them.
- **Arrow keys move along the axis that is closest to their direction on the screen.** Fixed axes
  would send the cursor left with ▶ once the plot is turned round. Without a cursor they turn by 10
  degrees.
- **N, or the key Z▶, goes to the next surface.** ▲ and ▼ do that in 2D, but are needed here.
- **z and both slopes are shown**, on the plot. Together with x and y, the line above would be too
  long for a phone. The slopes come from `deriv` with the other variable held still, and tell where a
  lowest or highest point is.
- A cursor behind a surface is pale. Its values are right all the same.

## D-099 — A missing real value stays missing (accepted, 2026-12-25)

- `max(sqrt(-4),1)` was 1 in every version so far, because `f64::max` ignores a NaN. It is ERR: NONREAL ANS now, like
  every other operation on √−4.
- `min`, `x^0`, `1^x` and `nthroot(x,1)` had the same fault and are corrected with it.
- It costs 2 of about 500 instructions per value of a graph.
- Curves of such functions now have a gap where they had a wrong value.

## D-100 — Curves count every value as work (accepted, 2026-12-26)

- D-091 only counted integrals. A Y= row full of 999nCr499 took 0.6 s per frame for 400 columns and
  would have taken 27 s for ten curves at 1800. Now `Expr::steps` counts there too, as for
  surfaces (D-097), out of the same 24 million steps.
- **A curve that is too long for one sample per pixel gets fewer**, evenly spread, but at least 16.
  Up to about 900 steps per value, which is a formula of some 2000 characters in each of ten rows,
  nothing changes.
- **Looking between the columns ends when the steps do.** The line is then joined instead of having
  a gap: a missing detail is better than a hole that is not there.
- **Measured** at 1800×900: 0.09 s for one such curve and 0.28 s for ten. Their table takes 0.33 s, as
  the only thing left that is not limited; fewer rows would be a different table.

## D-101 — Fit (accepted, 2026-12-26)

- **F, or the key ↕**, sets y in 2D and z in 3D from the values over what is in view. x stays: only the
  user knows which part matters.
- **It changes the view, not the stored window**, like zooming, so RESET leads back. WINDOW starts from
  the view and can keep it.
- **Poles are cut.** Quantiles alone cannot tell e^x or x²⁰, whose ends should be seen, from 1/x.
  So a value far outside the middle 90 % is looked at closely: where the function grows more than
  a hundredfold within one sample's distance, it is a pole.
- Each function gets its own range, and the axis has room for all. A pole of one cannot hide another.
- Four per cent of room and round ends. A constant gets a range around it. If there is nothing to
  see, nothing happens.

## D-102 — Points of interest (accepted, 2026-12-26)

- **One key, P**, moves the trace cursor to the next zero, minimum, maximum or intersection to the
  right, and round to the first again. The TI-84 has a menu and asks for bounds and a guess each
  time. A name on the plot says what was found.
- **At the same place** they come in the order above, one per press.
- **Changes of sign between 500 samples**, then Brent's method, which the solver uses too. Extremes come
  from the exact slopes (D-087) and are as precise as zeros; from the values alone, half of the
  digits would be lost.
- **Poles, jumps and gaps** change signs too. A root counts if the function has shrunk to a millionth,
  an extreme if values near it approach its own.
- **Round numbers are preferred** if they are as good a root: 0.7, not 0.7000000000000001. At a zero, y
  is shown as 0, and the slope at an extreme too, instead of what rounding leaves.
- **Not found:** points closer together than a 500th of the window, places where curves only touch,
  and extremes of functions with `deriv` or `integral`, whose slopes are not calculated.
- The work is limited as for drawing; what does not fit is not found.

## D-103 — No input method on Android (accepted, 2026-12-26)

- **The window has `ALT_FOCUSABLE_IM`**, which takes it away from input methods. Keys of an attached
  keyboard then always arrive as key events.
- The read-only line of D-063 was not enough. The system's keyboard opened once a key had been typed,
  and from then on text came as edits of the line, past the key handling. What was typed into a panel
  or for a prompt ended up in the line.
- Scripts that need an input method cannot be typed. The calculator reads none.
- iOS has no such switch and keeps the read-only line.
