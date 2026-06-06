# Transforms

Every transform in upstream `javascript-obfuscator`, cross-referenced to its planned Rust module.

Status: `❌` not started · `🚧` in progress · `✅` implemented & parity-verified.

| # | Transform | Status | Options | Rust module | Upstream source |
|---|---|---|---|---|---|
| 1 | Numbers to expressions | ✅ | `numbersToExpressions` | `transforms/numbers_to_expressions.rs` | `converting-transformers/NumberToNumericalExpressionTransformer.ts` |
| 2 | Split strings | ✅ | `splitStrings`, `splitStringsChunkLength` | `transforms/split_strings.rs` | `converting-transformers/SplitStringTransformer.ts` |
| 3 | Transform object keys | ✅⁴ | `transformObjectKeys` | `transforms/transform_object_keys.rs` | `converting-transformers/ObjectExpressionKeysTransformer.ts` |
| 4 | Identifier renaming | ✅² | `identifierNamesGenerator`, `renameGlobals`, `identifiersDictionary`, `identifiersPrefix`, `identifierNamesCache`, `reservedNames` | `transforms/rename_identifiers.rs` | `rename-identifiers-transformers/ScopeIdentifiersTransformer.ts` |
| 5 | Control flow flattening | ✅ | `controlFlowFlattening`, `controlFlowFlatteningThreshold` | `transforms/control_flow_flattening.rs` | `control-flow-transformers/ControlFlowTransformer.ts` |
| 6 | Dead code injection | ✅ | `deadCodeInjection`, `deadCodeInjectionThreshold` | `transforms/dead_code_injection.rs` | `dead-code-injection-transformers/DeadCodeInjectionTransformer.ts` |
| 7 | String array (extraction) | ✅³ | `stringArray`, `reservedStrings` | `transforms/string_array.rs` | `string-array-transformers/StringArrayTransformer.ts` |
| 8 | String array rotation | ✅ | `stringArrayRotate` | (within `transforms/string_array.rs`) | `string-array-transformers/StringArrayRotateFunctionTransformer.ts` |
| 9 | String array shuffle | ✅ | `stringArrayShuffle` | (within `transforms/string_array.rs`) | (within rotate transformer) |
| 10 | String array index shift | ✅ | `stringArrayIndexShift` | (within `transforms/string_array.rs`) | `string-array-transformers/StringArrayCallsWrapperTransformer.ts` |
| 11 | String array indexes type | ❌ | `stringArrayIndexesType` | (within string_array) | (within calls wrapper) |
| 12 | String array calls transform | ✅ | `stringArrayCallsTransform` | (within `transforms/string_array.rs`) | `string-array-transformers/StringArrayCallsTransformTransformer.ts` |
| 13 | String array encoding | ✅ | `stringArrayEncoding` (none/base64/rc4) | (within `transforms/string_array.rs`) | `string-array-transformers/StringArrayEncoding*.ts` |
| 14 | String array wrappers | ✅ | `stringArrayWrappersCount` (alias chain) | (within `transforms/string_array.rs`) | `string-array-transformers/StringArrayScopeCallsWrapperTransformer.ts` |
| 15 | Self-defending | ✅¹ | `selfDefending` | `transforms/self_defending.rs` | `custom-code-helpers/self-defending/` |
| 16 | Debug protection | ✅¹ | `debugProtection`, `debugProtectionInterval` | `transforms/debug_protection.rs` | `custom-code-helpers/debug-protection/` |
| 17 | Disable console output | ✅¹ | `disableConsoleOutput` | `transforms/disable_console_output.rs` | `custom-code-helpers/console-output/` |
| 18 | Domain lock | ✅¹ | `domainLock`, `domainLockRedirectUrl` | `transforms/domain_lock.rs` | `custom-code-helpers/domain-lock/` |

¹ Helper-injection transforms ship a functional guard but the injected template
itself is NOT yet re-obfuscated. Once string-array extraction lands, the
template-injection pipeline must run it over each helper for visual parity with
upstream. The behavior is identical today.

² Identifier renaming covers hex / mangled / mangled-shuffled / dictionary
generators, `renameGlobals`, exact-match `reservedNames`, `identifiersPrefix`,
and writes the `identifierNamesCache`. Property renaming (safe mode) ships in
`transforms/rename_properties.rs`. `renamePropertiesMode=unsafe` and
`ignoreImports` are scoped for a follow-up.

⁴ Transform-object-keys v1 rewrites every non-computed `{key: value}` pair to its
computed form `{['key']: value}`. The key strings then flow into the string-array
extraction pipeline. Upstream additionally splits the object literal into multiple
statements; that statement-level rewrite is scoped for a follow-up.

³ String-array v1 ships extraction + dedup + a wrapper function. Rotation,
shuffle, encoding (base64/rc4), wrappers-count, calls-transform, and
index-shift are tracked as separate transforms (T-08…T-13). The basic
extraction already accounts for the majority of upstream's visual
obfuscation; the remaining sub-transforms layer additional defenses on top.
`stringArrayThreshold` gating is currently uniform-on; per-string sampling
arrives with the rotation transform that shares the RNG.
| 19 | Unicode escape sequence | ✅ | `unicodeEscapeSequence` | `src/unicode_escape.rs` (pipeline post-process) | `finalizing-transformers/EscapeSequenceTransformer.ts` |
| 20 | Source map | ✅ | `sourceMap`, `sourceMapFileName`, `sourceMapMode` (inline / separate) | (cross-cutting, in `pipeline.rs`) | `source-map/` |
| 21 | Identifier names cache | ✅ | `identifierNamesCache` | (within rename_identifiers) | `options/normalizer-rules/IdentifierNamesCacheRule.ts` |

## Ordering

See `docs/ARCHITECTURE.md#transform-ordering`. Numbers correspond loosely to upstream's `NodeTransformersRunner` order; verify against upstream when implementing.

## Open questions

- **`reservedStrings`** is a regex list in upstream. Decide: do we use the `regex` crate (RE2 syntax) or `fancy-regex` (full PCRE)? Upstream uses JS regex which is closer to PCRE.
- **`identifierNamesCache`** schema: must be JSON-compatible with upstream so caches generated by one tool work in the other. Schema lives in `IdentifierNamesCacheStorage.ts`.
