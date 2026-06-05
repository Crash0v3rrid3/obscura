# Skill: bench a transform

We track per-transform performance against upstream. Regressions block PRs.

## Adding a bench

`crates/obfuscator-core/benches/<name>.rs`:

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use obfuscator_core::{obfuscate, ObfuscatorOptions};

fn bench(c: &mut Criterion) {
    let input = include_str!("../../../fixtures/corpus/<name>/realistic.js");
    let opts = ObfuscatorOptions {
        seed: 1,
        // enable only this transform...
        ..ObfuscatorOptions::default()
    };
    c.bench_function("<name>/realistic", |b| {
        b.iter(|| obfuscate(black_box(input), black_box(opts.clone())))
    });
}

criterion_group!(benches, bench);
criterion_main!(benches);
```

Add to the crate's `Cargo.toml`:

```toml
[[bench]]
name = "<name>"
harness = false

[dev-dependencies]
criterion = { version = "0.5", features = ["html_reports"] }
```

## Running

```bash
cargo bench -p obfuscator-core --bench <name>
```

Reports land in `target/criterion/<name>/report/index.html`.

## Compare against upstream

`tools/bench-harness/run.sh <name>` runs both:
- Rust via criterion.
- Upstream via `hyperfine 'node tools/bench-harness/upstream-runner.js <fixture> <options>'`.

Reports a ratio. Target: ≥10× for single-threaded, ≥50× with rayon.

## Profiling

```bash
# Flamegraph
cargo install flamegraph
CARGO_PROFILE_BENCH_DEBUG=true cargo flamegraph --bench <name>

# samply (macOS-friendly)
cargo install samply
samply record cargo bench --bench <name>
```

Common wins:
- Eliminate intermediate `String` allocs — use `oxc_allocator` arenas.
- Replace per-node visits with batched passes.
- Use `rayon::iter::ParallelIterator` for transforms that are embarrassingly parallel (e.g. encoding many strings).
- SIMD for Base64 / RC4 (`base64-simd` crate).
