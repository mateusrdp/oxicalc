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

## D-011 — v0.1 display format: 10 decimal places, not TI-84 significant digits (accepted, 2026-12-18)

`format_result` renders fixed-point with up to 10 decimal places (trailing
zeros and a dangling dot trimmed) and auto-falls back to `{:.9e}` at
|v| >= 1e10 or |v| < 1e-9. The TI-84 FLOAT mode instead shows 10
*significant digits* — e.g. the TI-84 renders `123456.789123456` as
`123456.7891`, where v0.1 shows all ten decimal places. The deviation is
deliberate for v0.1: the milestone plan specified `{:.10}`, and ROADMAP v0.2
owns display notation (NORMAL/SCI/ENG modes, fraction/decimal toggle). Do
not "fix" this ad hoc in later milestones; fold it into the v0.2 notation
work instead.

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
