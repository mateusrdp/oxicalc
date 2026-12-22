# AGENTS.md — repository conventions

Conventions for coding agents and contributors. User instructions in a
kickoff brief or direct request take precedence over this file.

**Audience: OpenCode sessions.** Claude Code sessions use `CLAUDE.md`
instead; keep the two files audience-specific (system/machine context goes
in `CLAUDE.md` + `docs/LEARNINGS.md`, not here).

## Quality gates

All gates must be green before every commit and before any PR is merged:

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all
```

Fix errors **and** warnings. No `#[allow]` suppressions without a recorded
reason in `docs/DECISIONS.md`.

## Branch model

- `main` — protected; milestone tags only. Never commit directly.
- `develop` — integration branch.
- Feature branches `feat/vX.Y-topic` (or `fix/...`, `chore/...`) branch off
  `develop`, merge back via PR with green CI.
- Merging to `main` happens only at milestone completion, followed by an
  annotated tag `vX.Y.Z`.

## Commits

- Conventional-commit style subject line (e.g. `feat(core): ...`,
  `docs: ...`, `chore: ...`), imperative mood, ≤ 72 characters.
- Small, focused commits; one logical change each.

## Session protocol

- Implement exactly **one milestone per session**; stop and hand control back
  when the milestone is complete. Do not start the next milestone until the
  user explicitly says so.
- Context is scarce (128k window): read only `AGENTS.md`, `ROADMAP.md`, the
  milestone's section, and the specific files needed. Use search/grep instead
  of reading whole files or trees; never dump large files into context.
- At session start: read the latest entry in `docs/journal/` and
  `docs/LEARNINGS.md` (the stack/machine learnings register).
- When you learn something reusable about the stack or this machine, append
  it to `docs/LEARNINGS.md` in the same session.
- **Math correctness guardrail:** every milestone ships golden-file tests —
  known-good expected outputs verified against TI-84 behavior, Wolfram, or
  published tables. Never accept "looks right" for math.
- At session end, in this order:
  1. **Ask the user any open questions** (product, scope, decisions) before
     ending — do not end a session with unresolved questions unasked.
  2. **Refine and document the plan**: update `ROADMAP.md` (tick finished
     items, sharpen the next milestone's spec with what was learned).
  3. Write `docs/journal/NNN-<milestone>.md` (≤ 30 lines): what was done,
     decisions made, what the next session must know. This journal is the
     handoff mechanism across sessions.
  4. **Commit the updated roadmap and plan** (roadmap + journal + any doc
     changes).
  5. Last action: emit a paste-ready **handoff prompt** for the next session
     — the milestone to implement, pointers to the latest journal entry and
     `ROADMAP.md`, resolved open questions, and the quality gates. Never end
     a session silently.

## UI design principles (every milestone)

- Feel like a premium instrument, not a web form: dark/light themes,
  consistent spacing, monospace or tabular numerals for results, clear
  visual hierarchy between input line and result.
- MathPrint ambition: display fractions, exponents and results in natural
  notation as screen space allows (start simple in v0.1–v0.2: Unicode
  superscripts + a/b strings; richer rendering later if cheap).
- Dual input, not keyboard-first (D-036): every operation works by
  keyboard shortcut and by mouse/touch on the on-screen GUI. The TI-84 is
  inspiration and reference for the feature set, not the interaction
  model; new UI surfaces ship dual-input from day one.
- No dialogs where an inline affordance works; mode switches reachable in
  ≤ 2 interactions from anywhere.
- Every milestone ends with a short self-review of UI consistency; note UI
  debt in the journal entry rather than accumulating it silently.

## Scope discipline

- Implement only the current milestone (see `ROADMAP.md`). Do not build
  ahead; record deferred ideas in `docs/journal/` or `docs/DECISIONS.md`.
- `oxicalc-core` stays free of UI and platform dependencies.
- Every new dependency must be justified in `docs/DEPENDENCIES.md` and
  recorded in `docs/DECISIONS.md`. Std first.
- Prefer the simpler approach; ask before large changes from a small prompt.

## Documentation

- Architectural/product decisions go in `docs/DECISIONS.md` (ID, date,
  status, rationale).
- Keep `README.md`, `ROADMAP.md`, and `docs/` updated in the same PR that
  changes behavior.
