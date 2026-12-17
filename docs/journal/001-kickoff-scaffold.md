# 001 — Kickoff and scaffold (2026-12-18)

## Done

- Verified toolchain (rustc 1.100.1) and gh auth (mateusrdp); created the
  public repo `mateusrdp/oxicalc`.
- Confirmed crate versions: slint 1.19.1, serde 1.0.230, toml 1.2.3.
- Scaffolded the cargo workspace: `oxicalc-core` (zero deps), `oxicalc-app`
  (Slint placeholder window). Root docs + CI (fmt + clippy + test).
- Recorded decisions D-001..D-008 in docs/DECISIONS.md.
- Bootstrapped `main` (pushed once, then locked: PR + required `check`);
  pushed `develop`.
- Restored the lost kickoff prompt; rebuilt ROADMAP.md with the full
  v0.1–v0.8 roadmap; AGENTS.md now carries the session-end directive
  (ask questions, refine roadmap, record plan, commit, handoff prompt),
  UI principles, and the math guardrail.
- Local gates green; CI green on develop (fix: runners need
  `libfontconfig-dev` for Slint's font stack).

## Next (session 02)

- v0.1 core: tokenizer, Pratt parser, domain-generic evaluator (float),
  TI-84 percent semantics, golden-file math tests.
- v0.1 app: Basic-mode UI (input/result/history with ANS recall), config
  persistence (mode, angle unit) with round-trip tests.

## Open questions

- F-Droid compatibility of the Slint royalty-free license: verify at the
  packaging milestone (v0.6).
- Roadmap v0.2+: resolved — full roadmap restored from the kickoff prompt.
