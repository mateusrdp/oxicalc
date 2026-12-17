# AGENTS.md — repository conventions

Conventions for coding agents and contributors. User instructions in a
kickoff brief or direct request take precedence over this file.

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
  when the milestone is complete.
- At session start: read the latest entry in `docs/journal/`.
- At session end: write `docs/journal/YYYY-MM-DD-session-NN.md` (≤ 30 lines):
  what was done, decisions made, next steps, open questions.
- The **last action of every session**: emit a paste-ready **handoff prompt**
  for the next session — the milestone to implement, pointers to the latest
  journal entry and `ROADMAP.md`, open questions to resolve, and the quality
  gates. Never end a session silently.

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
