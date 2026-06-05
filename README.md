# rust-javascript-obfuscator

A Rust port of [javascript-obfuscator](https://github.com/javascript-obfuscator/javascript-obfuscator), targeting **100% feature parity** and **10–100× speedup**.

Built on the [oxc](https://oxc.rs/) JavaScript toolchain. Ships as:

- A Rust library crate (`obfuscator-core`)
- A CLI binary (`obfuscator-cli`) — drop-in replacement for upstream's CLI
- A Node.js native addon (`obfuscator-napi`) via [napi-rs](https://napi.rs/) — drop-in replacement for the npm package
- A WebAssembly build (`obfuscator-wasm`)

## Status

In development. See [`docs/AGENT_ONBOARDING.md`](docs/AGENT_ONBOARDING.md) if you're an AI agent picking up work.

## Quick start (once built)

```bash
cargo install --path crates/obfuscator-cli
obfuscator-cli input.js --output out.js --options config.json
```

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
