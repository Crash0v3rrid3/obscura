# PRIMER — read this first

You are an AI agent picking up work on `rust-javascript-obfuscator`. This page gets you productive in 5 minutes. After reading, you should be able to: pick a task, build it, test it, and ship it without grepping the repo blind.

## What this project is

A **Rust port of [javascript-obfuscator]** with two non-negotiable goals:

1. **100% feature parity** with the upstream npm package (verified by corpus diff against goldens).
2. **10–100× speedup** vs upstream (verified by criterion benchmarks).

Ships as: Rust library crate, CLI, napi-rs native addon (drop-in npm replacement), WASM build.

[javascript-obfuscator]: https://github.com/javascript-obfuscator/javascript-obfuscator

## Locked decisions (DO NOT REVISIT without explicit user direction)

| Decision | Value | Why |
|---|---|---|
| Parser/AST | `oxc_*` 0.134 | Fastest Rust JS toolchain; full ES2024+; has `oxc_semantic` for scope resolution (needed for identifier renaming). |
| Why not tree-sitter | — | Tree-sitter is a CST parser, no scope analysis, weaker codegen. Wrong tool for this job. |
| Surfaces | crate + CLI + napi + WASM | One workspace, four artifacts. |
| Parity bar | 100%, verified by upstream diff | No "good enough." If upstream produces output X for input I with options O, we produce X too. |
| MSRV | 1.96 | Pinned in `rust-toolchain.toml`. |
| RNG | `ChaCha20Rng` only | Determinism contract. Never `thread_rng`. |
| License | MIT | Matches upstream. |

## Glossary (upstream terminology you'll see)

- **CFF** — Control Flow Flattening. Rewrites linear statement blocks into a switch-dispatch state machine.
- **String array** — Centralized table of all string literals. Each call site is rewritten to indirect through the table, optionally with rotation/shuffling/encoding.
- **Dead code injection** — Insert no-op branches gated by opaque predicates.
- **Self-defending** — Inject a guard that breaks if the code is reformatted (beautified).
- **Debug protection** — Inject anti-debugger logic (`debugger` loops, interval checks).
- **Identifier renaming** — Replace variable/function names with hex (`_0x1a2b`), mangled, or dictionary-derived names. Scope-aware.
- **Domain lock** — Runtime hostname check; refuses to execute on unlisted domains.

Full per-transform spec: `docs/TRANSFORMS.md`.

## Repository map (where to find things)

```
crates/obfuscator-core/                   The engine. ~95% of the work lives here.
    src/lib.rs                            Public API surface.
    src/options.rs                        Full upstream option mirror (camelCase serde).
    src/context.rs                        Shared mutable state (RNG, identifier cache).
    src/pipeline.rs                       parse → transforms → codegen.
    src/error.rs                          ObfuscationError. No unwraps.
    src/transforms/mod.rs                 Trait + registry (transform ordering).
    src/transforms/<name>.rs              One file per transform.
    tests/transform_<name>.rs             Per-transform integration tests.
crates/obfuscator-cli/                    clap-based CLI. Mirrors upstream flags.
crates/obfuscator-napi/                   napi-rs Node addon.
crates/obfuscator-wasm/                   wasm-bindgen build.

fixtures/corpus/                          JS inputs (hand-picked + real-world).
fixtures/golden/                          Upstream-generated expected outputs.
                                          Layout: golden/<option-set-hash>/<fixture>.js

tools/parity-harness/                     Node script: runs upstream, emits goldens.
    generate.js                           CLI: `node generate.js <fixture-or-glob>`.
    package.json                          Depends on `javascript-obfuscator`.
tools/bench-harness/                      criterion + hyperfine wrappers.

docs/ARCHITECTURE.md                      Pipeline order, scope tracking, transform contract.
docs/TRANSFORMS.md                        Per-transform spec + upstream source pointers.
docs/TASKS.md                             Open work. Claim a row, ship a PR.
docs/AGENT_ONBOARDING.md                  5-minute path for a fresh agent (this doc, longer form).

.agents/PRIMER.md                         THIS FILE.
.agents/skills/                           Recipes: add-transform, verify-parity, bench-transform.
.agents/agents/                           Subagent definitions for parallel fan-out.
```

## Upstream source map

When you need to know "how does upstream do X?", look at:

| Topic | Upstream path (within `javascript-obfuscator/src/`) |
|---|---|
| Option defaults | `options/presets/DefaultPreset.ts` |
| Transform ordering | `node-transformers/NodeTransformersRunner.ts` |
| String array transform | `node-transformers/string-array-transformers/` |
| Identifier renaming | `node-transformers/rename-identifiers-transformers/` |
| Control flow flattening | `node-transformers/control-flow-transformers/` |
| Dead code injection | `node-transformers/dead-code-injection-transformers/` |
| Self-defending template | `custom-code-helpers/self-defending/templates/` |
| Debug protection template | `custom-code-helpers/debug-protection/templates/` |

When you read upstream, paste the relevant TypeScript inline into your PR description so reviewers can verify the port.

## How to do the work

### 1. Pick a task

`docs/TASKS.md` lists open work, ordered roughly by dependency. Pick one with no open `blockedBy`. Claim it by setting your name in the task row.

### 2. Set up

```bash
git config core.hooksPath .githooks            # one-time
cd tools/parity-harness && npm install && cd ../..   # one-time
cargo test --workspace                          # baseline must be green
```

### 3. Implement

Follow the recipe in `.agents/skills/add-transform.md`. TDD: fixture + golden → failing test → impl → green test → parity diff = empty.

### 4. Verify

```bash
cargo test -p obfuscator-core
cargo test --workspace --test parity -- --include-ignored
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

### 5. Commit

Conventional Commits enforced by `.githooks/commit-msg`:
- `feat(string-array): implement base64 encoding`
- `fix(identifier-rename): respect ignoreImports for ESM`
- `perf(codegen): elide redundant clones`

## Parallel work

If you're orchestrating multiple transforms in parallel: spawn each implementer agent with `isolation: 'worktree'` (the Agent tool param) so file edits don't collide. One merge-agent integrates worktrees serially, re-running the full test suite at each merge.

Subagent definitions in `.agents/agents/`:
- `transform-implementer.md` — implements one transform end-to-end.
- `parity-investigator.md` — given a corpus diff failure, finds upstream behavior and fixes the Rust impl.
- `perf-optimizer.md` — profiles a transform and proposes optimizations.

## When you're stuck

- **Parity diff failing?** → `.agents/skills/verify-parity.md` has the debug recipe.
- **Don't know what option does what?** → `docs/TRANSFORMS.md` cross-references each option to its upstream source file.
- **oxc API question?** → https://docs.rs/oxc/0.134.0/ or read `crates/obfuscator-core/src/pipeline.rs` for a working example.
- **Genuine blocker?** → Stop, write what you tried into the PR description, ask the user.

## Anti-patterns (don't)

- Don't add new options or transforms upstream doesn't have. We're a port, not a fork. Extensions land after v1.
- Don't `unwrap` "just for now." Errors propagate. Period.
- Don't use `thread_rng` or `SystemTime`. Determinism breaks parity tests.
- Don't skip the parity diff because "the output looks right." If it's not byte-identical to upstream goldens (modulo documented divergences), it's not done.
- Don't write a transform without reading the upstream source for it first.
