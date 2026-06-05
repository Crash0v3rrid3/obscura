# Tasks

Claimable work. Tasks within the same phase are independent unless `blockedBy` is set. Claim by editing the row with your agent name + date.

Legend: status = `open` | `claimed:<agent>` | `in-review` | `done`

## Phase 1 — Pipeline plumbing (sequential)

| ID | Task | Status | blockedBy | Notes |
|---|---|---|---|---|
| P1-01 | Wire `oxc_semantic::SemanticBuilder` via `crate::semantic::build` helper | done | — | Transforms call helper directly; trait stays simple. |
| P1-02 | Add `tests/parity.rs` integration harness (loads fixtures, runs both sides, diffs) | done | — | Scaffold landed; `#[ignore]`'d full sweep activates as transforms come online. |
| P1-03 | Wire source-map plumbing through codegen (stubbed output for now) | open | — | Real impl in Phase 2 task T-19. |

## Phase 2 — Transforms (parallel; one agent per row)

Spawn a `transform-implementer` subagent per row with `isolation: 'worktree'`.

| ID | Transform | Status | blockedBy | Owner |
|---|---|---|---|---|
| T-01 | Numbers to expressions | open | P1-01 | — |
| T-02 | Split strings | open | P1-01 | — |
| T-03 | Transform object keys | open | P1-01 | — |
| T-04 | Identifier renaming | open | P1-01 | — |
| T-05 | Control flow flattening | open | T-04 | Must run after renaming. |
| T-06 | Dead code injection | open | T-05 | Must run after CFF. |
| T-07 | String array (extraction) | open | T-04 | — |
| T-08 | String array rotation | open | T-07 | — |
| T-09 | String array shuffle | open | T-07 | — |
| T-10 | String array index shift | open | T-07 | — |
| T-11 | String array calls transform | open | T-07 | — |
| T-12 | String array encoding (base64/rc4) | open | T-07 | — |
| T-13 | String array wrappers | open | T-07 | — |
| T-14 | Self-defending | open | — | Helper injection; order-late. |
| T-15 | Debug protection | open | — | Helper injection; order-late. |
| T-16 | Disable console output | open | — | Helper injection; order-late. |
| T-17 | Domain lock | open | — | Helper injection; order-late. |
| T-18 | Unicode escape sequence | open | — | Codegen-time finalizer. |
| T-19 | Source map (real impl) | open | P1-03 | — |
| T-20 | Identifier names cache (multi-file persistence) | open | T-04 | — |

## Phase 3 — Surfaces (parallel; one agent per row)

| ID | Task | Status | blockedBy | Notes |
|---|---|---|---|---|
| S-01 | Expand CLI to full upstream flag parity | open | — | Upstream CLI in `javascript-obfuscator/src/cli/JavaScriptObfuscatorCLI.ts`. |
| S-02 | napi-rs full API surface + npm package wrapper | open | — | Drop-in replacement: `require('rust-javascript-obfuscator')` API matches upstream. |
| S-03 | WASM build + size optimization (`wasm-opt -Oz`) | open | — | Bench against upstream in browser. |
| S-04 | Run upstream's own test suite against our napi addon | open | S-02 | Pass rate = 100% is the bar. |

## Phase 4 — Performance

| ID | Task | Status | blockedBy | Notes |
|---|---|---|---|---|
| PF-01 | Add criterion benches for each transform | open | (Phase 2) | One per transform. |
| PF-02 | Profile + rayon-parallelize string array encoding | open | T-12 | Embarrassingly parallel. |
| PF-03 | Profile + optimize CFF (largest expected hot spot) | open | T-05 | — |
| PF-04 | Add `tools/bench-harness/` upstream comparison runner | open | — | hyperfine + node. |
| PF-05 | Ship perf-regression CI job | open | PF-04 | Fails PR if any bench regresses >5%. |
