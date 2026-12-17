# Roadmap

One milestone per session. Every milestone ends with green quality gates
(`cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`,
`cargo test --all`), golden-file tests where math is involved, and a journal
entry. `main` is tagged only at milestone completion.

## v0.1 — Core engine + Basic mode  ← current milestone

Scope:

- [ ] `oxicalc-core`: tokenizer
- [ ] `oxicalc-core`: hand-rolled Pratt parser (zero deps — D-007)
- [ ] `oxicalc-core`: evaluator generic over a numeric domain trait (D-008),
      float backend first
- [ ] Operators: `+`, `-`, `*`, `/`, `^`, `%`; unary minus; parentheses;
      decimal literals
- [ ] Constants: `pi`, `e`
- [ ] TI-84 percent semantics
- [ ] `oxicalc-app`: Basic mode UI — input line, result, history
- [ ] Keyboard-driven interaction (no mouse-driven UI)
- [ ] Config persistence: mode field, angle-unit field (round-trip tested)
- [ ] Golden-file math tests

Explicitly out of scope for v0.1:

- Advanced functions (trig, logs, stats)
- Graphing
- Mouse-driven UI

## v0.2 and beyond — TBD

Later milestones will be detailed with the product owner at the end of the
v0.1 session and recorded here with checkboxes before implementation begins.
