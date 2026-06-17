# obscura

A Rust port of [javascript-obfuscator](https://github.com/javascript-obfuscator/javascript-obfuscator), built on the [oxc](https://oxc.rs/) JavaScript toolchain.

It aims for **behavioral parity** with upstream (obfuscated output is functionally equivalent, verified by a 321-test conformance suite) and a large speedup on typical inputs. Parity is behavioral, not byte-equal: a different RNG (ChaCha20 vs JS `Math.random`) and a different code generator (oxc vs escodegen) make byte-identical output unachievable by design. Most transforms are shipped; a few are still partial or unimplemented. See [`docs/TRANSFORMS.md`](docs/TRANSFORMS.md) for the authoritative per-transform status and [`docs/BENCHMARK.md`](docs/BENCHMARK.md) for the performance numbers and the upstream baseline they were measured against.

Ships as:

- A Rust library crate (`obscura-core`)
- A CLI binary (`obscura`, published as `obscura-cli` on crates.io) — drop-in replacement for upstream's CLI
- A Node.js native addon (`obscura-napi`) via [napi-rs](https://napi.rs/) — drop-in replacement for the npm package
- A WebAssembly build (`obscura-wasm`)

## Status

In development. See [`docs/AGENT_ONBOARDING.md`](docs/AGENT_ONBOARDING.md) if you're an AI agent picking up work.

## Usage

Install the CLI:

```bash
cargo install obscura-cli
# or from a local checkout:
cargo install --path crates/obscura-cli
```

### Single file

```bash
obscura input.js --output out.js
# stdin → stdout
cat input.js | obscura - --output -
# defaults to <stem>-obfuscated.js next to the input
obscura input.js
```

### Directory mode

```bash
obscura ./src --output ./dist \
    --exclude '**/vendor/**' --exclude '**/*.min.js'
```

Walks the input tree, mirrors the directory layout under `--output`, and
obfuscates every `.js` file. Use `--exclude` (repeatable, or comma-separated)
to skip globs. When `--identifier-names-cache-path` is set the identifier
cache is shared across files for stable cross-file renames.

### Options

`obscura` accepts the full upstream `javascript-obfuscator` flag set.
JSON config is loaded with `--config <path>`; any flags you pass on the command
line override values from the config file. Boolean flags accept both `--foo`
and `--no-foo`; multi-value flags (`--domain-lock`, `--reserved-names`,
`--string-array-encoding`, …) accept space- or comma-separated values.

Note: some upstream options are parsed for CLI compatibility but not yet
fully specialized — see the “Parsed but ignored” table in
[`docs/TRANSFORMS.md`](docs/TRANSFORMS.md) for the current list.

```bash
obscura input.js \
    --config opts.json \
    --output out.js \
    --seed 42 \
    --string-array --string-array-threshold 0.9 \
    --string-array-encoding base64 rc4 \
    --domain-lock alpha.com beta.com \
    --identifier-names-generator mangled \
    --source-map --source-map-mode separate
```

With `--source-map --source-map-mode separate` the sidecar `.map` file is
written next to the output. `inline` embeds the map as a data URI in the
output JS. Run `obscura --help` for the full flag listing.

## Repo layout

```
crates/        Rust workspace
fixtures/      JS inputs + per-option upstream golden outputs
tools/         Parity & benchmark harnesses
.agents/       AI-agent harness (PRIMER, skills, subagent defs)
docs/          ARCHITECTURE, TRANSFORMS, TASKS, AGENT_ONBOARDING
```

## Development

```bash
# Enable git hooks (run once)
git config core.hooksPath .githooks

# Build
cargo build --workspace

# Test
cargo test --workspace

# Lint
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings

# Parity check (requires Node.js)
cd tools/parity-harness && npm install && cd ../..
cargo test --workspace --test parity -- --include-ignored
```

## License

MIT.
