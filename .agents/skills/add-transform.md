# Skill: add a transform

End-to-end TDD recipe for adding one new transform. Follow steps in order.

## 0. Read upstream first

Find the transform's upstream source under `javascript-obfuscator/src/node-transformers/`. Read it. Note:
- Which options it consumes.
- Which AST node types it visits.
- What invariants it assumes (already-renamed identifiers? string array already built?).
- Its position in `NodeTransformersRunner.ts`'s ordering — this determines where to register it.

Paste the relevant TypeScript into your PR description for reviewers.

## 1. Add options

If the transform introduces new options, add them to `crates/obfuscator-core/src/options.rs`:

- camelCase field names (the struct has `#[serde(rename_all = "camelCase")]`).
- Defaults matching upstream's `DefaultPreset`.
- Validation in `ObfuscatorOptions::validate()` if there are constraints.
- Add a test under `mod tests` proving JSON roundtrip works.

## 2. Write the transform module

Create `crates/obfuscator-core/src/transforms/<name>.rs`:

```rust
//! <Name>Transform — port of upstream's <UpstreamName>Transformer.
//!
//! Upstream source: javascript-obfuscator/src/node-transformers/<...>.ts
//! Options consumed: <list>

use oxc_allocator::Allocator;
use oxc_ast::ast::Program;

use crate::context::ObfuscationContext;
use crate::error::Result;
use crate::transforms::TransformStage;

pub struct NameTransform;

impl TransformStage for NameTransform {
    fn name(&self) -> &'static str { "<name>" }

    fn apply<'a>(
        &self,
        allocator: &'a Allocator,
        program: &mut Program<'a>,
        ctx: &mut ObfuscationContext,
    ) -> Result<()> {
        // Gate: do nothing if the option is off.
        if !ctx.options.<gating_option> {
            return Ok(());
        }
        // Implementation...
        Ok(())
    }
}
```

Patterns:

- **Visitor:** use `oxc_ast_visit::VisitMut` for mutation, `Visit` for read-only passes.
- **Allocation:** clone strings into `allocator` via `oxc_allocator::Vec::new_in` / `Box::new_in`.
- **Scope info:** if you need scope/binding info, run `oxc_semantic::SemanticBuilder` in `apply`. (See `pipeline.rs` for an example.)
- **RNG:** use `ctx.rng.gen_range(...)`. Never `thread_rng`.

## 3. Register the transform

In `crates/obfuscator-core/src/transforms/mod.rs`, add:

```rust
pub mod <name>;
```

And insert into `registry()` at the upstream-ordered position:

```rust
pub fn registry() -> Vec<Box<dyn TransformStage>> {
    vec![
        // ...predecessors...
        Box::new(<name>::NameTransform),
        // ...successors...
    ]
}
```

## 4. Add fixtures

Under `fixtures/corpus/<name>/`, drop 3–10 representative `.js` files:
- Trivial case (one function, one statement).
- Edge case (empty body, single token).
- Real-world snippet (small lodash function or similar).

Each fixture should focus on the new transform's behavior; don't bundle unrelated features.

## 5. Generate goldens

```bash
node tools/parity-harness/generate.js --transform <name>
```

This runs upstream `javascript-obfuscator` against each `fixtures/corpus/<name>/*.js` with the transform enabled (and only the transform enabled, plus its dependencies), and writes goldens to `fixtures/golden/<name>/`.

**Always pin the seed** in the generator — both sides must use the same seed for byte-identical output.

## 6. Write tests

`crates/obfuscator-core/tests/transform_<name>.rs`:

```rust
use obfuscator_core::{obfuscate, ObfuscatorOptions};

#[test]
fn trivial_case_matches_golden() {
    let source = include_str!("../../../fixtures/corpus/<name>/trivial.js");
    let golden = include_str!("../../../fixtures/golden/<name>/trivial.js");
    let opts = ObfuscatorOptions {
        seed: 1,
        // enable only this transform...
        ..ObfuscatorOptions::default()
    };
    let out = obfuscate(source, opts).expect("obfuscate");
    pretty_assertions::assert_eq!(out.code.trim(), golden.trim());
}
```

Add a test per fixture. Use `similar` or `pretty_assertions` for readable diffs.

## 7. Iterate

```bash
cargo test -p obfuscator-core --test transform_<name>
```

Failing? See `.agents/skills/verify-parity.md`.

## 8. Bench

```bash
# Add a criterion bench in benches/<name>.rs
cargo bench -p obfuscator-core --bench <name>
```

Compare against upstream via the napi shim (`tools/bench-harness/run.sh`).

## 9. Lint + ship

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Commit:
```
feat(<name>): implement <description>
```
