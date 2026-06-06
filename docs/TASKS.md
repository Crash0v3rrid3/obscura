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
| T-01 | Numbers to expressions | done | P1-01 | shipped |
| T-02 | Split strings | done | P1-01 | shipped |
| T-03 | Transform object keys | done | P1-01 | shipped (bracket-key v0; statement-split is follow-up) |
| T-04 | Identifier renaming | done | P1-01 | shipped |
| T-05 | Control flow flattening | done | T-04 | dispatch-table per function-body |
| T-06 | Dead code injection | done | T-05 | opaque-false branch insertion |
| T-07 | String array (extraction) | done | T-04 | shipped |
| T-08 | String array rotation | done | T-07 | shipped |
| T-09 | String array shuffle | done | T-07 | shipped |
| T-10 | String array index shift | done | T-07 | shipped |
| T-11 | String array calls transform | done | T-07 | alias-chain wrappers |
| T-12 | String array encoding (base64/rc4) | done | T-07 | shipped |
| T-13 | String array wrappers | done | T-07 | shipped (alias chain via wrappersCount) |
| T-14 | Self-defending | done | — | shipped (helper template not yet re-obfuscated) |
| T-15 | Debug protection | done | — | shipped (helper template not yet re-obfuscated) |
| T-16 | Disable console output | done | — | shipped (helper template not yet re-obfuscated) |
| T-17 | Domain lock | done | — | shipped (helper template not yet re-obfuscated) |
| T-18 | Unicode escape sequence | done | — | post-process pass over codegen output |
| T-19 | Source map | done | P1-03 | inline + separate modes wired through oxc_codegen |
| T-20 | Identifier names cache (multi-file persistence) | done | T-04 | read + write round-trip |
| T-21 | Rename properties (safe mode) | done | T-04 | shipped — safe mode only; unsafe TBD |
| T-22 | Re-obfuscate helper templates | open | T-04, T-07 | run rename + string-array over injected helpers |

## Phase 3 — Surfaces (parallel; one agent per row)

| ID | Task | Status | blockedBy | Notes |
|---|---|---|---|---|
| S-01 | Expand CLI to full upstream flag parity | done | — | All ~50 upstream flags wired; directory mode; cache round-trip. |
| S-02 | napi-rs full API surface + npm package wrapper | done | — | `obfuscate` + `obfuscateMultiple` + `ObfuscationResult` class; `npm/` package. |
| S-03 | WASM build + size optimization (`wasm-opt -Oz`) | done | — | `wasm-pack` config + browser harness in `wasm-demo/`; ~1.95 MB raw. |
| S-04 | Conformance suite vs upstream API (`tools/conformance-suite/`) | done | S-02 | 321 tests covering every upstream option × 18 fixtures + API surface + determinism + cache round-trip + source map. |

## Phase 4 — Performance

| ID | Task | Status | blockedBy | Notes |
|---|---|---|---|---|
| PF-01 | Add criterion benches for each transform | open | (Phase 2) | One per transform. |
| PF-02 | Profile + rayon-parallelize string array encoding | open | T-12 | Embarrassingly parallel. |
| PF-03 | Profile + optimize CFF (largest expected hot spot) | open | T-05 | — |
| PF-04 | Add `tools/bench-harness/` upstream comparison runner | open | — | hyperfine + node. |
| PF-05 | Ship perf-regression CI job | open | PF-04 | Fails PR if any bench regresses >5%. |
