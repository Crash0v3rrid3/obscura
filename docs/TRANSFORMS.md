# Transforms

Feature-parity matrix for [`javascript-obfuscator`](https://github.com/javascript-obfuscator/javascript-obfuscator).

**Upstream baseline:** `javascript-obfuscator@4.1.1` (pinned in `tools/parity-harness/package.json`).
**Upstream latest:** `5.4.3`. See [Upstream version gap](#upstream-version-gap) below for what's missing.

**Parity model:** behavioral, not byte-equal. Different RNG (ChaCha20 vs JS `Math.random`-derived) and different codegen (oxc vs escodegen) make byte-equal output unachievable. The conformance suite (`tools/conformance-suite/run.js`, 321 tests) executes obfuscated output via `vm.runInNewContext` and asserts behavioral equivalence with the input. `tests/parity.rs` runs a re-parse sweep over 19 fixtures × 16 option sets.

Status: `❌` not started · `🚧` partial · `✅` shipped.

## Transforms

| #  | Transform                    | Status | Rust module                                  | Upstream source                                                          |
|----|------------------------------|--------|----------------------------------------------|--------------------------------------------------------------------------|
| 1  | Numbers to expressions       | ✅     | `transforms/numbers_to_expressions.rs`       | `converting-transformers/NumberToNumericalExpressionTransformer.ts`      |
| 2  | Split strings                | ✅     | `transforms/split_strings.rs`                | `converting-transformers/SplitStringTransformer.ts`                      |
| 3  | Transform object keys        | 🚧¹    | `transforms/transform_object_keys.rs`        | `converting-transformers/ObjectExpressionKeysTransformer.ts`             |
| 4  | Identifier renaming          | ✅     | `transforms/rename_identifiers.rs`           | `rename-identifiers-transformers/ScopeIdentifiersTransformer.ts`         |
| 5  | Rename properties (safe)     | 🚧²    | `transforms/rename_properties.rs`            | `rename-properties-transformers/RenamePropertiesTransformer.ts`          |
| 6  | Control flow flattening      | ✅     | `transforms/control_flow_flattening.rs`      | `control-flow-transformers/ControlFlowTransformer.ts`                    |
| 7  | Dead code injection          | ✅     | `transforms/dead_code_injection.rs`          | `dead-code-injection-transformers/DeadCodeInjectionTransformer.ts`       |
| 8  | String array extraction      | ✅     | `transforms/string_array.rs`                 | `string-array-transformers/StringArrayTransformer.ts`                    |
| 9  | String array rotation        | ✅     | (in `string_array.rs`)                       | `string-array-transformers/StringArrayRotateFunctionTransformer.ts`      |
| 10 | String array shuffle         | ✅     | (in `string_array.rs`, O(N) via inverse vec) | (within rotate transformer)                                              |
| 11 | String array index shift     | ✅     | (in `string_array.rs`)                       | `string-array-transformers/StringArrayCallsWrapperTransformer.ts`        |
| 12 | String array calls transform | ✅     | (in `string_array.rs`)                       | `string-array-transformers/StringArrayCallsTransformTransformer.ts`      |
| 13 | String array encoding        | ✅     | (in `string_array.rs`, base64 + RC4)         | `string-array-transformers/StringArrayEncoding*.ts`                      |
| 14 | String array wrappers        | 🚧³    | (in `string_array.rs`, alias chain)          | `string-array-transformers/StringArrayScopeCallsWrapperTransformer.ts`   |
| 15 | String array indexes type    | ❌     | —                                            | (within calls wrapper)                                                   |
| 16 | Self-defending               | ✅⁴    | `transforms/self_defending.rs`               | `custom-code-helpers/self-defending/`                                    |
| 17 | Debug protection             | ✅⁴    | `transforms/debug_protection.rs`             | `custom-code-helpers/debug-protection/`                                  |
| 18 | Disable console output       | ✅⁴    | `transforms/disable_console_output.rs`       | `custom-code-helpers/console-output/`                                    |
| 19 | Domain lock                  | ✅⁴    | `transforms/domain_lock.rs`                  | `custom-code-helpers/domain-lock/`                                       |
| 20 | Unicode escape sequence      | ✅     | `unicode_escape.rs` (codegen post-process)   | `finalizing-transformers/EscapeSequenceTransformer.ts`                   |
| 21 | Source map                   | 🚧⁵    | (in `pipeline.rs`)                           | `source-map/`                                                            |
| 22 | Identifier names cache       | ✅     | (in `rename_identifiers.rs` + `context.rs`)  | `options/normalizer-rules/IdentifierNamesCacheRule.ts`                   |

¹ **Transform object keys (v0):** rewrites every non-computed `{key: value}` pair to its computed bracket form `{['key']: value}`. The key strings then flow into the string-array extraction pipeline. Upstream additionally splits the object literal into multiple statements; that statement-level rewrite is pending.

² **Rename properties (safe mode only):** ships the `safe` mode (skips a WELL_KNOWN blacklist of built-in property names — `constructor`, `prototype`, `__proto__`, `toString`, `valueOf`, `hasOwnProperty`, `length`, `name`, `default`, `then`, `catch`, `finally`, `call`, `apply`, `bind`). `renamePropertiesMode=unsafe` is parsed but treated as `safe`. `ignoreImports` not yet honored.

³ **String array wrappers (alias chain):** `stringArrayWrappersCount` builds an alias chain. `stringArrayWrappersType` (`variable` vs `function`), `stringArrayWrappersChainedCalls`, and `stringArrayWrappersParametersMaxCount` are parsed but not yet specialized.

⁴ **Helper-injection transforms:** the injected helper template ships **raw** — not yet routed through rename + string-array. Behavior is identical to upstream; visual output diverges. Tracked as **T-22** in `docs/TASKS.md`. Shared injection plumbing lives in `transforms/template.rs`.

⁵ **Source map auto-disable:** `oxc_codegen` asserts monotonic spans, but synthesizing transforms emit nodes with `SPAN::default()`. When any of `stringArray`, `controlFlowFlattening`, `deadCodeInjection`, `numbersToExpressions`, `splitStrings`, `transformObjectKeys`, `selfDefending`, `debugProtection`, `disableConsoleOutput`, or `domainLock` is enabled, `sourceMap` silently disables. Inline + separate modes both work when no synthesizing transform runs.

## Pipeline order (`transforms/mod.rs::registry`)

Mirrors upstream's `NodeTransformersRunner` sequence. Numeric prefix is execution order, not row number above.

1. `numbers_to_expressions`
2. `split_strings`
3. `transform_object_keys`
4. `rename_identifiers`
5. `rename_properties`
6. `control_flow_flattening`
7. `dead_code_injection`
8. `string_array`
9. `disable_console_output`
10. `self_defending`
11. `domain_lock`
12. `debug_protection`  *(last-inserted ends up first in the program body, wrapping everything else)*

## Option coverage

48 options declared in `options.rs`. Behavior status as of current code:

### Fully consumed
`compact`, `controlFlowFlattening`, `controlFlowFlatteningThreshold`, `deadCodeInjection`, `deadCodeInjectionThreshold`, `debugProtection`, `debugProtectionInterval`, `disableConsoleOutput`, `domainLock`, `domainLockRedirectUrl`, `identifierNamesCache`, `identifierNamesGenerator`, `identifiersDictionary`, `identifiersPrefix`, `numbersToExpressions`, `renameGlobals`, `renameProperties`, `reservedNames`, `reservedStrings`, `seed`, `selfDefending`, `sourceMap`, `sourceMapFileName`, `sourceMapMode`, `splitStrings`, `splitStringsChunkLength`, `stringArray`, `stringArrayCallsTransform`, `stringArrayEncoding`, `stringArrayIndexShift`, `stringArrayRotate`, `stringArrayShuffle`, `stringArrayThreshold`, `stringArrayWrappersCount`, `transformObjectKeys`, `unicodeEscapeSequence`.

### Parsed but ignored
| Option                                       | Notes                                                                |
|----------------------------------------------|----------------------------------------------------------------------|
| `forceTransformStrings`                      | No-op; per-string force-list not wired into string-array sampling.   |
| `ignoreImports`                              | Imports always renamed when `renameGlobals=true`.                    |
| `log`                                        | Always silent.                                                       |
| `optionsPreset`                              | Field exists; preset-merge logic not applied (caller must set fields).|
| `renamePropertiesMode`                       | Treated as `safe` regardless of value.                               |
| `simplify`                                   | Always on (matches default-preset behavior, but flag is inert).      |
| `sourceMapBaseUrl`                           | Not emitted into the source map URL.                                 |
| `sourceMapSourcesMode`                       | Always `sources-content`.                                            |
| `stringArrayCallsTransformThreshold`         | Calls transform applies uniformly; per-call sampling not wired.      |
| `stringArrayIndexesType`                     | Always `hexadecimal-number`; numeric-separator variant not emitted.  |
| `stringArrayWrappersChainedCalls`            | Wrapper chains are always linear.                                    |
| `stringArrayWrappersParametersMaxCount`      | Wrappers emit a fixed parameter count.                               |
| `stringArrayWrappersType`                    | Always `variable`; `function` variant not emitted.                   |
| `target`                                     | Helper templates are not specialized per target.                     |

## Upstream version gap

We're pinned to **4.1.1**; upstream's latest is **5.4.3** (released 2026-05-21).

### Feature deltas not yet implemented

- **Import attributes** parsing (5.4.0) — `import x from 'y' with { type: 'json' }`.
- **`renameProperties` for private fields/methods** `#foo`, `#bar()` (5.4.0).
- **Skip `process.env.*`** during identifier renaming (5.2.0).
- **Skip `import.meta.*`** during identifier renaming (4.2.0).
- **`.mjs` / `.cjs` CLI extensions** (4.2.0) — needs verification in CLI directory walker.
- **`domainLock` lowercase normalization** (5.4.1).
- **Unicode surrogate-pair identifier spacing** in compact mode after `return` / `throw` / `typeof` (5.4.1).
- **Updated reserved DOM property blacklist** (5.4.0) — refresh `rename_properties.rs`'s WELL_KNOWN set against upstream's current list (e.g. `Array.prototype.at()`).

### Correctness fixes potentially applicable

- **Control flow flattening** + optional chaining: `foo?.(arg)` (5.4.3), spread + conditional objects (5.2.0), `?.` chains (4.2.0).
- **Transform object keys**: sequence-expression evaluation order (5.4.0), single-statement-loop hoisting (5.2.1), mangled-generator shadowing (5.2.1).
- **`await` as identifier** in non-async context (5.2.1).
- **Dead code injection** breaking on `arguments` in class static blocks / class field initializers (5.2.1).
- **ClassExpression** as CallExpression callee (4.2.0); name-reference-vs-import resolution inside class body (5.3.1).
- **`reservedNames`**: preservation when `stringArray`/`deadCodeInjection` are on (5.4.0); throws instead of infinite-looping when patterns match all generated names (5.4.0).
- **Destructuring in class static blocks** not renamed when `renameGlobals=false` (5.4.0).
- **Annex B function hoisting** for block-scoped function declarations in non-strict mode (5.2.0).

### Out of scope

Pro API integration (5.0.0–5.3.0) is closed-source and paid-tier. Not relevant to the OSS port.

## Verification

```bash
# Workspace tests (122 tests, includes per-transform integration files)
cargo test --workspace

# Parity sweep — re-parses outputs across 19 fixtures × 16 option sets
cargo test --workspace --test parity -- --include-ignored

# Conformance suite — 321 tests, asserts behavioral equivalence via vm.runInNewContext
cp target/release/libobscura_napi.dylib npm/obscura.node
cd tools/conformance-suite && node run.js

# Lints
cargo clippy --workspace --all-targets -- -D warnings
```

## See also

- `docs/ARCHITECTURE.md` — pipeline ordering, scope tracking, lifetime model.
- `docs/TASKS.md` — open work items, including T-22 (helper-template re-obfuscation).
- `docs/BENCHMARK.md` — performance numbers vs upstream.
