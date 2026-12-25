# Roadmap

Feature reference: **TI-84 Plus CE** — the TI-84 is inspiration and
reference for the **feature set** (mode system, MathPrint-style notation,
ANS/memory behavior), not the interaction model. Do not clone the
50-button layout literally.

Interaction model (D-036): **keyboard and mouse/touch in parallel.**
OxiCalc is not keyboard-driven: every operation is reachable by keyboard
shortcut and by on-screen GUI control (numbers and operations). The GUI
input layer is v0.4; it is critical for the mobile milestone.

Product priorities, in order: **(1) performance, (2) portability,
(3) UI polish.** Every milestone keeps input-to-render instant and core
logic free of Linux-only or desktop-only assumptions.

## Milestone rules

- Implement **exactly one milestone per working session**. Do not start the
  next until the user explicitly says so.
- Every milestone ends with `cargo fmt --all --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test --all` green;
  commit in small steps; merge to `develop` via PR.
- **Math correctness guardrail:** every milestone ships golden-file tests —
  known-good expected outputs verified against TI-84 behavior, Wolfram, or
  published tables. Never accept "looks right" for math.
- `main` receives a milestone only when complete, followed by tag `vX.Y.Z`.
- Context is scarce: read only `AGENTS.md`, this file, the milestone
  section, and the specific files needed. Search/grep instead of dumping
  whole files or trees into context.

Order is fixed. Reorderings to date: v0.3's finance piece was pulled
earlier on request, and the GUI input layer moved ahead of matrix mode
(D-036, 2026-12-21).

---

## v0.1 — Core engine + Basic mode  (difficulty: easy) — done (merged, PR #1)

- [x] Cargo workspace (`oxicalc-core`, `oxicalc-app`), Slint wired up
      (done in session 01 scaffold)
- [x] Core: tokenizer + Pratt parser + evaluator over a numeric-domain
      trait; float backend (D-007, D-008)
- [x] Operations: `+ - * / ^ %`, unary minus, parentheses, decimals
- [x] Constants: `pi`, `e`. Percent semantics matching TI-84 (D-010)
- [x] App: Basic mode UI — input line, result display, keyboard-driven,
      history scrollback (ANS recall). Degenerate-simple: one screen
- [x] Settings persistence (config file): mode field (only "basic" for
      now), angle-unit field (unused until v0.2 but stored)
- [x] Golden tests for the engine; unit tests for config round-trip

Out of scope: any advanced function, any graphing, mouse-driven UI.

## v0.2 — Scientific mode + notation polish  (easy–moderate) — done (session 03)

- [x] Scientific mode: sin/cos/tan (DEG/RAD toggle, TI-84 semantics incl.
      trig of multiples of pi), asin/acos/atan, ln/log, exp, sqrt/nth root,
      factorial, abs, round/int, min/max, nPr/nCr, 10^x, e^x
- [x] Fraction/decimal display toggle; scientific/engineering notation
      formats (NORMAL/SCI/ENG like the TI-84)
- [x] Memory: ANS, STO/RCL to named variables, 27-letter-style variable
      storage (simplified: a–Z single letters fine)
- [x] Mode menu with persistence of the selected mode
- [x] `1E5`-style scientific-notation input (tokenizer + parser)
- [x] Implicit multiplication (`2π`, `2(3+4)`, `3 sin(30)`)

Review pass (session 03, post-milestone): whole-branch review findings
fixed TDD — **C1** `ncr` hang on huge operands (symmetry reduction, golden
pin), **I1** non-finite `Ok` results never commit to ANS/history/STO/input
(D-024, headless UI test via `i-slint-backend-testing`, D-023), **M-1**
unreachable postfix guard documented. UI verified on a private Xvfb display
(recipe in `docs/LEARNINGS.md`); the on-device pass remains with the user.

Carry-overs from v0.1 (session 02) — addressed in v0.2 (session 03); the
on-device visual/keyboard pass itself remains with the user (UI debt in
`docs/journal/003-v0.2-scientific.md`):

- ANS already resolves through the evaluator's single-variable hook
  (`evaluate_with_vars`); STO/RCL should generalize that hook into a named
  variable map rather than add a second mechanism.
- Angle unit is stored in config (`deg`/`rad`, D-009) but unused until the
  trig functions land; the DEG/RAD toggle consumes it then.
- `format_result` already auto-falls back to scientific notation at
  |v| >= 1e10 or |v| < 1e-9; NORMAL/SCI/ENG display modes formalize this
  instead of replacing it.
- The v0.1 UI is keyboard-only and was verified by build only (no
  slint-viewer in the dev environment); budget an on-device keyboard and
  visual pass here.
- Input/depth limits are configurable via the TOML file (D-013); a
  settings UI surface for them belongs with the v0.2 mode-menu work.

Confirmed v0.2 scope (user decision, session 02): `1E5`-style
scientific-notation input and implicit multiplication (`2π`, `2(3+4)`)
are both IN v0.2.

## v0.3 — Statistics + numeric solver + Finance mode  (moderate) — done (session 04, PR #3 merged)

Learned in v0.2 that apply here:

- The mode-menu overlay (Task 10) and scientific keypad strip (Task 11) are
  the patterns to extend for Statistics/Finance modes and their function
  strips; `MENU_ROWS` is a constant if more rows are needed.
- Golden-table infrastructure (`golden_table_v2` + cited-source rows) is the
  template for published statistics/finance table tests.
- `statrs` for distributions is a new dependency: justify in
  `docs/DEPENDENCIES.md` + `docs/DECISIONS.md` first (v0.1/v0.2 policy).
- Named variables (a–Z, `variables.toml`) exist; decide whether stat lists
  reuse them or get their own storage before designing the list editor.

- [x] Numeric solver: solve f(x)=g(x) for x (Newton/secant/bisection hybrid
      with TI-84-like Solver UX; bounds are a hard constraint, D-034)
- [x] Polynomials: real roots only, no degree cap; sign-change scan +
      bisection/Newton; "roots may be approximate" note when inconclusive
      (DC-6, D-035)
- [x] Statistics mode: enter/edit lists (L1–L6, `lists.toml`, D-026), 1-var
      stats (mean, median, Sx/σx, min/max, sum), Lin/Quad/Exp/Ln regressions,
      normal/binomial/Poisson/t via `statrs` (D-025)
- [x] **Finance mode:** TVM solver (N, I%, PV, PMT, FV — solve any one),
      simple/compound/continuous interest quick tools. Pure arithmetic,
      no new deps
- [x] Golden tests from published statistics/finance tables (cited sources;
      anchor-fidelity rule for last-ULP deviations)
- [x] Full-matrix Xvfb verification: all 4 modes + solver + list editor +
      TVM + interest + poly overlays render and compute (session 04,
      journal 004)

Deferred from v0.3 (recorded, user-approved): see journal 004 debt list —
sci-strip row clipped at preferred 620px height (v0.2 origin) and the
polish carry-overs now listed under v0.5 (moved by D-036).

## v0.4 — On-screen GUI input layer + mouse support  (moderate) — done (session 05, PR #4)

The interaction-model change (D-036): OxiCalc stops being keyboard-driven.
Design spec first (`docs/superpowers/specs/`), then implement.

- [x] On-screen numeric/operation keypad (digits, `+ - * / ^ ( )`, ENTER,
      backspace, mode-relevant function keys), clickable in every mode;
      keyboard shortcuts keep working — no regression
      (Compact + Full layouts, mode-adaptive; Tasks 1–5, 7)
- [x] Mouse/touch pass over existing surfaces: input line, mode menu,
      keypad strips, stat/finance/solver/poly overlays — verify every
      control is clickable and fix gaps; history interaction by click
      (menu rows + CLOSE, four overlay CharPads, STO letter picker,
      history rows with drag pan + click-to-recall; Tasks 6, 8–10)
- [x] Touch-ready hit targets and spacing (full mobile UX stays in the
      mobile milestone)
- [x] Contract tests for the new input paths + Xvfb matrix re-verification
      including mouse injection (265 tests; 79/79 mouse-only Xvfb checks,
      journal 005)

Learned in v0.4 that apply to v0.5:

- The shared `CharPad` component (display glyph / fired ASCII sentinel
  dispatch) is the reusable pattern for any new symbol-entry surface —
  matrix dimension entry and element editing should reuse it, not fork it.
- Click-vs-drag on scrollable surfaces needs the <5px both-axes gate +
  Flickable interception (Task 10); matrix editor scrolling inherits this.
- Xvfb XTEST mouse-injection driver recipe is in `docs/LEARNINGS.md`
  (2026-12-22 entry); reuse it for matrix-mode verification.
- Menu-numeric-row editing now has an on-screen digit pad (D-041); matrix
  dimensions (rows/cols 1–99?) may want the same treatment — decide from
  source, not guess.

Deferred from v0.4 (recorded, user-approved 2026-12-22): REG X/Y stage
display, post-poly-SOLVE keypad clip, Stat OK overlay behavior — all moved
to the v0.5 polish carry-overs list below.

## v0.5 — Matrix mode  (moderate) — done (D-047 to D-049, journal 007)

Moved behind the GUI input layer by D-036 (2026-12-21).

- [x] Matrix editor (dimensioned entry), `+ - * /`, transpose, determinant,
      inverse, RREF, identity — dual-input UI per D-036
- [x] `nalgebra` for matrix arithmetic (D-037): app-level dependency
      following the `statrs` precedent; `oxicalc-core` stays
      dependency-free. Justify in `docs/DEPENDENCIES.md` +
      `docs/DECISIONS.md` before touching manifests
- [x] Complex numbers only if already free from earlier milestones;
      otherwise skip (skipped: they were not)

How it fits the code (since the v0.4 review, D-045):

- Each matrix feature is a `Panel` in `oxicalc-app/src/panels`, with its
  arithmetic in `src/math/matrix.rs`. Storage is a `Stored<Matrices>`.
- The editor has one text row per matrix row (`1, 2, 3`), read by
  `number_list`.
- Determinant, inverse and division share one LU factorization; a singular
  matrix is reported as `ERR: SINGULAR`.

The polish carry-overs from v0.2–v0.4 are done (review, journal 006):
keypad clipping at 620px and after a polynomial solve, history notation, the
dead clamp, the `69!` and `1E5+1` goldens, the `÷` key, the duplicated
overlays, and the ambiguous regression stages.

## v0.6 — Basic graphing  (moderate–hard) — done (D-050 to D-052, journal 008)

- [x] Y= style editor: up to 10 function slots (TI-84 style), enable/disable
- [x] Plot: rectangular functions only. Pan (drag), zoom in/out/reset,
      standard window
- [x] Trace: cursor with coordinate readout
- [x] Table view: x/table generated from active functions with configurable
      TblStart/ΔTbl

Explicitly OUT: parametric, polar, sequences, inequalities, multiple
styles, 3D. None was needed.

## v0.7 — Desktop packaging + distribution  (moderate, DevOps-heavy) — done (D-053 to D-055, journal 009)

Packaging, fully self-hosted, **no third-party services**:

- [x] **.deb** + apt repo: CI builds .deb, signs with a key stored in repo
      secrets, publishes a static apt repo (Packages + Release files) to
      GitHub Pages. One-time keygen documented in `docs/PACKAGING.md`
- [x] **.rpm** + dnf repo: `createrepo_c` in CI, static repo on the same
      Pages site
- [x] **Flatpak**: build bundle in CI; publish a static flatpak repo on
      Pages (custom remote, no flathub)
- [x] **AppImage**: built and attached to releases
- [x] GitHub Action **"Release"**: manual `workflow_dispatch` that
      takes whatever is on main, builds ALL artifacts (deb, rpm, flatpak
      bundle+repo, AppImage), publishes them (Pages + GitHub Release), and
      updates repo metadata. One button for the user. It creates the tag, so
      there is no trigger on tags
- [x] F-Droid prep: verify Slint license acceptability; document F-Droid
      build metadata requirements in `docs/PACKAGING.md` for later

## GUI pass (requested, between milestones) — done (D-056, D-057, journal 010)

- [x] Compact, colour-coded keypad that folds away
- [x] Resizable, scrollable canvas
- [x] One combo box for all constants, by mode
- [x] Three modes: basic, scientific, finance (D-058), with accounting tools (D-059,
      journal 011)

## v0.8 — Mobile: Android + iOS  (hard) — done (D-060 to D-065, journal 012)

- [x] Android: Slint Android shell, APK built and tested in CI, signed and attached to
      the release. Installed and updated through Obtainium
- [x] iOS: Slint iOS shell as an Xcode project, built and tested in the simulator.
      App Store distribution needs an Apple developer account (third party) and is
      out of scope by design
- [x] Touch: hit targets, screen sizes, rotation, safe areas, pinch zoom, the app's
      own keypad instead of the system's keyboard. Start and frame times measured in
      an emulator (journal 012)
- [x] Larger digit keys, and symbols instead of words on keys and tabs, everywhere

Checked on a real phone since: the owner uses the Android app there, and it works well.

Not done: F-Droid (D-064).

## v0.9 — Exact arithmetic + algebraic solving  (hard) — done (D-066 to D-070, journal 013)

- [x] The exact domain: integers and fractions of up to 10 000 bits, by our own code
      instead of `rug`/`num-rational` (D-066), and angles that know their unit
- [x] Exact results (a/b, multiples of π) with a key to switch, kept in `ans`,
      variables and the memory
- [x] Polynomials: factorization over the rationals up to degree 40, roots with
      square and cube roots up to degree 4 where feasible. Full CAS is explicitly
      OUT of scope
- [x] The v0.1 domain trait took the exact backend without a change (D-067)

Not done: exact matrices, and square roots outside of polynomials, which stay decimals.

> Note: numbered v0.9 after the D-036 reordering (the kickoff §3 "v0.9"
> reference now matches; §5's v0.8 label is superseded).

## v0.10 — Exact square roots + exact matrices  (hard) — done (D-071 to D-077, journal 014)

- [x] Square roots of rationals stay exact on the input line, and sums of them within a
      limit: `sqrt(8)` = 2√2, (1+√5)/2, √2·√3 = √6. One implementation for the input
      line and the polynomials
- [x] Exact sin, cos, tan and their inverses where the result is such a number
- [x] abs, int, round, min and max decide signs and order exactly
- [x] `√` can be typed and read back, so variables keep such numbers
- [x] Matrices of exact entries give exact results: + − × ÷, inverse, determinant,
      transpose, identity, RREF. The a/b key switches them, and long fractions stay
      readable on a phone
- [x] Files of v0.8 and v0.9 load unchanged
- [x] Requested on the way: modes, topics and setup in one row of small buttons (D-077)
- [x] Bounded work: no input freezes the app. Graphs, the solver and fractions are as fast
      as before; an operation on float matrices takes about 1 µs longer (D-075)

Out of scope: nested radicals and cube roots outside of polynomials, a CAS, complex
numbers.

## v0.11 — Complex numbers  (hard) — done (D-080 to D-085, journal 015)

A setting in SETUP, "Complex results": off (the default), a+bi or r∠θ.

- [x] Off, everything behaves as before: `sqrt(-4)` is ERR: NONREAL ANS and `i` is a variable
- [x] On, `i` is the imaginary unit. A variable stored as `i` stays in the file but is hidden
- [x] r∠θ changes the display only and uses the current angle unit. Files hold a+bi
- [x] The engine: a complex `Number` whose parts are exact independently of each other, and a
      `ComplexDomain` that goes beyond the real numbers only where it has to
- [x] `+ - * / ^`, %, sqrt, nthroot, exp, ln, log, abs, sin, cos, tan and their inverses, and
      new `conj`, `real`, `imag`, `arg`. Principal values with the usual branch cuts
- [x] Complex values in `ans`, variables, the memory and the history, also after a restart
- [x] Complex roots of polynomials: exact for quadratics, numerical above
- [x] Keys for `i` and the new functions, on the smallest supported phone too
- [x] Real calculations and graphs as fast as before, and no input that freezes the app

Out of scope: complex matrices, lists, solver and graphs.

## v0.12 — Calculus  (hard) — done (D-086 to D-093, journal 016)

- [x] `deriv(f, x, a)`, with an optional 4th argument 2 for the second derivative, and
      `integral(f, x, a, b)`. Values only, no formulas
- [x] A node of their own in `Expr`, in which the variable is bound
- [x] Derivatives by automatic differentiation: a `Dual<D>` domain over any `Domain`, exact
      where the function is
- [x] An error where there is no slope; real functions only, also with complex results on
- [x] Integrals by adaptive Gauss–Kronrod on floats, with an error if they do not converge
      and a limit on the work, which is lower in plots
- [x] Both usable in Y=; dy/dx in trace, area on the plot
- [x] Keys for both and for `x`, on the smallest supported phone too

Out of scope: a CAS, infinite limits, derivatives of integrals.

## v0.13 — 3D plots  (hard) — done (D-094 to D-099, journal 017)

- [x] Measured first: handing the picture over to Slint. It takes up to 6 ms without a graphics
      card, so the quality can stay the same while turning
- [ ] The same on a real phone, which was not possible in the session
- [x] z = f(x, y) in Z1–Z4, with a 2D/3D switch in the graph topic; rotate, zoom, trace with
      the slopes in x and y
- [x] Our own software renderer with a depth buffer, drawing into a Slint image. No new
      dependency
- [x] Redraw on change only; rotating reuses the sampled surface
- [x] Poles, jumps, gaps and the ends of the box; limited work for any function
- [x] Keys by keyboard and touch, on the smallest supported phone too
- [x] Files of v0.12 load unchanged
- [x] `max(sqrt(-4),1)` and its relatives are ERR: NONREAL ANS

Out of scope: parametric and implicit surfaces, contour maps.

## v0.14 — Consolidation: fit and points of interest — done (D-100 to D-102, journal 018)

- [x] Every value counts as work in 2D plots too, so no function can hold up the app
- [x] A key that fits the range of y, or of z in 3D, to the values, also next to poles
- [x] A key that moves the trace cursor to the next zero, extreme or intersection
- [x] By keyboard and touch, on the smallest supported phone too

Out of scope: extremes of surfaces, points where curves only touch, inflection points.
