# Dependency policy

1. **Std first.** The Rust standard library before any crate.
2. **Few dependencies.** Every dependency must be justified here and in
   `docs/DECISIONS.md`.
3. **`oxicalc-core` stays pure.** No UI or platform dependencies in core;
   any core dependency needs special justification.
4. **License review.** Only permissive or GPL-compatible licenses.
5. **One UI stack.** Slint is the only UI framework; do not add a second.

## Current inventory (scaffold, 2026-12-18)

| Crate | Version | Used by | Purpose | License |
|---|---|---|---|---|
| `slint` | 1.19.1 | oxicalc-app | Declarative UI toolkit | GPL-3.0-only OR royalty-free |
| `slint-build` | 1.19.1 | oxicalc-app (build) | Compiles `.slint` at build time | GPL-3.0-only OR royalty-free |

Planned for v0.1 (added when first used, per policy rule 2):

| Crate | Version | Used by | Purpose | License |
|---|---|---|---|---|
| `serde` (+ `derive`) | 1.0.230 | oxicalc-app | Config (de)serialization | MIT OR Apache-2.0 |
| `toml` | 1.2.3 | oxicalc-app | Config file format | MIT OR Apache-2.0 |

`oxicalc-core`: **no dependencies** by design (D-007, D-008).

Transitive dependencies are accepted as-is from Slint and serde/toml; they
are reviewed only when a dependency is added or updated.
