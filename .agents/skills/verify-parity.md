# Skill: verify parity

How to run the corpus diff harness and debug failures.

## Running

```bash
# Generate all goldens (only re-run when fixtures or upstream version changes)
node tools/parity-harness/generate.js --all

# Run the Rust-side parity diff
cargo test --workspace --test parity -- --include-ignored
```

The parity test loads each `fixtures/corpus/**/*.js`, finds the matching `fixtures/golden/<option-set-hash>/<path>.js`, runs the Rust obfuscator with the same options + seed, and asserts byte-equal output.

## When a diff fails

Failures fall into a few categories. Diagnose in this order.

### 1. RNG drift

If multiple fixtures fail simultaneously and the diffs grow worse the deeper into the program you read, suspect RNG drift: an extra (or missing) `rng.gen_*` call somewhere is desyncing the stream.

Find it:
```bash
RUST_LOG=trace cargo test --test parity -- --nocapture <one_failing_fixture>
```
Add `tracing::debug!` calls before each `rng.gen_*` in the suspect transform. Compare call count vs upstream's behavior.

### 2. Identifier collision / scope bug

If renamed identifiers don't match upstream:
- Verify `oxc_semantic::SemanticBuilder` ran before the rename transform.
- Verify reserved names (`options.reserved_names`) are excluded.
- Check whether upstream renames properties / globals differently per `renameGlobals` / `renameProperties` flags.

### 3. Codegen difference (false positive)

Sometimes the AST is correct but `oxc_codegen` emits slightly different syntax than upstream's escodegen (e.g. `"` vs `'`, parens around expressions). These are semantically equivalent but byte-different.

Options:
- Fix in oxc codegen (preferred — fast feedback loop).
- Add the divergence to `tests/parity.rs::ACCEPTED_DIVERGENCES` with a comment explaining why it's safe.

Never silently relax the diff — every accepted divergence MUST be documented and reviewed.

### 4. Upstream version drift

If failures appear after no Rust change:
```bash
cd tools/parity-harness && npm ls javascript-obfuscator
```
Upstream may have shipped a new release. Pin the version in `tools/parity-harness/package.json` and regenerate goldens.

## Reproducing a single failure

```bash
node tools/parity-harness/generate.js --fixture fixtures/corpus/<name>/<file>.js --options '{"seed":1,"stringArray":true}' --out /tmp/upstream.js
cargo run -p obfuscator-cli -- fixtures/corpus/<name>/<file>.js -o /tmp/ours.js --seed 1
diff /tmp/upstream.js /tmp/ours.js | head -50
```

## Bisecting

If `cargo test --test parity` was green yesterday and red today, bisect:
```bash
git bisect start HEAD HEAD~10
git bisect run cargo test --test parity
```
