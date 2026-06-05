# Architecture

## Crate layout

```
obfuscator-core      Engine: parse → semantic → transforms → codegen
    ├─ options.rs    Full upstream option mirror (camelCase JSON-compatible)
    ├─ context.rs    Shared state: seeded RNG, identifier cache, reserved names
    ├─ pipeline.rs   Top-level driver
    ├─ transforms/   One file per transform; all impl TransformStage
    └─ error.rs      ObfuscationError; library code is no-unwrap

obfuscator-cli       clap binary, flag-compatible with upstream CLI
obfuscator-napi      napi-rs cdylib, JS API matches upstream npm package
obfuscator-wasm      wasm-bindgen build
```

## Pipeline

```
source: &str
   ↓
oxc_parser::Parser → Program<'a>
   ↓
oxc_semantic::SemanticBuilder → ScopeTree, SymbolTable
   ↓
for stage in registry():
    stage.apply(allocator, &mut program, &mut ctx)
   ↓
oxc_codegen::Codegen → String (+ optional sourcemap)
```

## Transform ordering

Upstream `javascript-obfuscator` defines a strict ordering in `src/node-transformers/NodeTransformersRunner.ts`. We mirror it 1:1 because transforms have order-sensitive dependencies. The canonical order is:

1. **Preparing** — initialization, scope setup, ESM/CJS handling.
2. **Obfuscating** — first pass: numeric obfuscation, transform object keys, split strings.
3. **Renaming identifiers** — rename globals + locals + properties (scope-aware via `oxc_semantic`).
4. **Control flow flattening** — must run AFTER renaming so it operates on the obfuscated identifiers.
5. **Dead code injection** — must run after CFF so injected blocks don't break CFF state machines.
6. **String array** — extract literal strings; must run AFTER all transforms that might emit new strings.
7. **String array transformers** — rotation, shuffling, calls transform, encoding.
8. **String array wrappers** — wrap accessors in functions/variables.
9. **Finalizing** — self-defending, debug protection, console disable, domain lock injected as helpers at top of program.

Each transform's module documents which step it implements and links to upstream source.

## Determinism

`(source, options)` → deterministic output. Achieved by:

- `ObfuscationContext::rng` is `ChaCha20Rng::seed_from_u64(...)`.
- Seed = `options.seed` if non-zero, else `FxHasher(source)`. Both deterministic.
- All transforms draw randomness exclusively from `ctx.rng`.
- Hash maps in observable output use `rustc_hash::FxHashMap` (deterministic across runs) or are sorted before serialization.

## Error handling

- Library code MUST NOT `unwrap` / `expect` / `panic`. Enforced by clippy lints in each crate.
- All fallible operations return `obfuscator_core::Result<T, ObfuscationError>`.
- The CLI converts to `anyhow::Result` at the binary edge.
- napi/wasm convert to their respective error types at the FFI edge.

## Parity verification

`tests/parity.rs` (workspace integration test) iterates every fixture, runs both upstream and Rust with matching seed + options, and asserts byte equality. Per-fixture overrides live in `tests/parity_overrides.toml`.

`ACCEPTED_DIVERGENCES` is a constant list of `(fixture, reason)` pairs allowing specific known-safe differences (e.g. quote style). Every entry must have a code review approving the divergence.
