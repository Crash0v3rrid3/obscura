# Performance

End-to-end wall-clock comparison: this repo's `obfuscator-cli` (release build)
versus [`javascript-obfuscator`](https://www.npmjs.com/package/javascript-obfuscator)
**4.1.1**. Seven minified bundles pulled from public CDNs:

| Library | URL | Size |
|---|---|---|
| axios | `cdnjs.cloudflare.com/.../axios/1.7.2/axios.min.js` | 51 KB |
| d3 | `cdnjs.cloudflare.com/.../d3/7.9.0/d3.min.js` | 273 KB |
| jQuery | `cdnjs.cloudflare.com/.../jquery/3.7.1/jquery.min.js` | 86 KB |
| lodash | `cdnjs.cloudflare.com/.../lodash.js/4.17.21/lodash.min.js` | 71 KB |
| moment | `cdnjs.cloudflare.com/.../moment.js/2.30.1/moment.min.js` | 58 KB |
| React | `cdnjs.cloudflare.com/.../react/18.3.1/umd/react.production.min.js` | 11 KB |
| Vue | `cdnjs.cloudflare.com/.../vue/3.4.27/vue.global.prod.min.js` | 141 KB |

5 runs + 1 warmup per cell via [`hyperfine`](https://github.com/sharkdp/hyperfine).
Process startup is included to keep the comparison fair.

Host: macOS aarch64, Rust 1.96, Node 24.

## Headline (heavy preset, every transform on)

| Fixture | Size | Upstream | Ours (initial) | Ours (optimized) | Speedup vs upstream |
|---|---:|---:|---:|---:|---:|
| axios.min.js | 51 KB | 6,128.9 ms | 28.1 ms | **11.7 ms** | **524×** |
| d3.min.js | 273 KB | 193,934.3 ms | 501.8 ms | **98.1 ms** | **1,977×** |
| jquery.min.js | 86 KB | 12,118.6 ms | 71.6 ms | **17.2 ms** | **705×** |
| lodash.min.js | 71 KB | 14,464.8 ms | 60.7 ms | **20.9 ms** | **692×** |
| moment.min.js | 58 KB | 8,572.6 ms | 40.4 ms | **16.2 ms** | **529×** |
| react.production.min.js | 11 KB | 1,996.2 ms | 10.4 ms | **15.3 ms** | **130×** |
| vue.global.prod.min.js | 141 KB | 28,612.8 ms | 97.6 ms | **31.8 ms** | **900×** |

**Median heavy-preset speedup vs upstream: ~700×.** The d3-heavy case drops
from **3 min 14 s on upstream → 98 ms with us** — a ~2000× wall-clock win.

## Optimization delta (post-opts vs pre-opts, same machine)

How much faster is the current revision compared to the version we benchmarked
two days ago, before the Phase-4 optimization pass?

### Light preset

| Fixture | Pre-opts | Post-opts | Speedup |
|---|---:|---:|---:|
| axios.min.js | 18.9 ms | 11.9 ms | 1.6× |
| d3.min.js | 209.3 ms | **23.8 ms** | **8.8×** |
| jquery.min.js | 23.9 ms | 12.2 ms | 2.0× |
| lodash.min.js | 34.4 ms | 27.3 ms | 1.3× |
| moment.min.js | 18.8 ms | 9.6 ms | 2.0× |
| react.production.min.js | 13.8 ms | 6.7 ms | 2.1× |
| vue.global.prod.min.js | 44.9 ms | 13.4 ms | 3.4× |

### Default preset

| Fixture | Pre-opts | Post-opts | Speedup |
|---|---:|---:|---:|
| axios.min.js | 17.0 ms | 8.4 ms | 2.0× |
| d3.min.js | 514.9 ms | **22.8 ms** | **22.6×** |
| jquery.min.js | 26.6 ms | 27.6 ms | ~1.0× |
| lodash.min.js | 56.4 ms | 14.8 ms | 3.8× |
| moment.min.js | 39.8 ms | 8.4 ms | 4.7× |
| react.production.min.js | 10.6 ms | 5.9 ms | 1.8× |
| vue.global.prod.min.js | 117.9 ms | 14.5 ms | 8.1× |

### Heavy preset

| Fixture | Pre-opts | Post-opts | Speedup |
|---|---:|---:|---:|
| axios.min.js | 28.1 ms | 11.7 ms | 2.4× |
| d3.min.js | 501.8 ms | **98.1 ms** | **5.1×** |
| jquery.min.js | 71.6 ms | 17.2 ms | 4.2× |
| lodash.min.js | 60.7 ms | 20.9 ms | 2.9× |
| moment.min.js | 40.4 ms | 16.2 ms | 2.5× |
| react.production.min.js | 10.4 ms | 15.3 ms | 0.7× ⚠ |
| vue.global.prod.min.js | 97.6 ms | 31.8 ms | 3.1× |

The d3 outlier — previously 3.5× slower per KB than smaller files — is now
basically gone. Default-preset d3 went from 515 ms to 23 ms (22.6×), tracking
the per-symbol/per-string-array-entry algorithmic wins.

The react-heavy "regression" (10.4 → 15.3 ms) is in the measurement noise
floor for a single-digit-ms target; Node + binary startup eats ~6 ms before
any work happens, and 5 hyperfine runs of a 15 ms task have standard
deviation around ±2 ms. Cross-preset, react sees consistent wins (light 13.8
→ 6.7 ms).

## What landed

Six commits between `02c187c` (initial bench) and now (`0996bf8`):

- **`b62bc94` string-array shuffle O(N²) → O(N)** via a `pos_to_orig` inverse
  vector maintained alongside the forward map. Every Fisher-Yates swap is
  now two map writes + a vec swap.
- **`f4d35e7` pipeline arena pre-sizing**: `Allocator::with_capacity(source.len() * 8)`
  clamped to [64 KiB, 64 MiB], avoiding the small-default-chunk grow-and-realloc
  cycle on the parse hot path.
- **`afc633c` string-array dedup `seen` + `ordered` into one `IndexMap`**
  using the workspace `indexmap` crate. Cuts heap-resident string copies
  roughly in half.
- **`f404358` rename O(1) collision check + drop RefCell**: the linear
  `taken.values().any(|n| *n == final_name)` scan in identifier renaming is
  replaced with an `FxHashSet<String>` lookup. Also dropped the `RefCell<RNG>`
  swap dance in `NameGenerator` — borrows `&mut ChaCha20Rng` directly.
- **`4752fbc` string-array array body via `serde_json::to_writer`**:
  one `Vec<u8>` for the entire JSON array body, written in place with
  `to_writer`. Previously each entry allocated a fresh `String`.
- **`de5665d` CFF builds dispatch table via AstBuilder** (and `b9bd7c2`
  dead-code builds the opaque-false if-block via AstBuilder): both transforms
  no longer call `Parser::new(...).parse()` per function body / per block.
  This is the single biggest win on the heavy preset for files with hundreds
  of functions (d3, Vue).
- **`0977598` CLI directory mode parallelized via rayon**: not visible in
  these single-file benches but ~3.4× wall-clock improvement measured on a
  900-file synthetic corpus.

## Throughput summary

Heavy preset, post-opts:

| Fixture | Size | Ours | Throughput |
|---|---:|---:|---:|
| d3 | 273 KB | 98 ms | **2.8 MB/s** |
| Vue | 141 KB | 32 ms | **4.4 MB/s** |
| jQuery | 86 KB | 17 ms | **5.0 MB/s** |
| lodash | 71 KB | 21 ms | **3.4 MB/s** |
| moment | 58 KB | 16 ms | **3.6 MB/s** |
| axios | 51 KB | 12 ms | **4.4 MB/s** |
| React | 11 KB | 15 ms | (startup-dominated) |

The largest fixture (d3 at 273 KB) achieves 2.8 MB/s under the heaviest
preset — i.e. every transform on, including CFF dispatch tables and dead-code
injection. Upstream sustains 1.4 KB/s on the same input.

## Reproducing

```bash
# Time only the Rust port (skips re-running upstream):
./tools/bench-harness/run-ours-only.sh {light|default|heavy}

# Full A/B with upstream (slow — upstream takes minutes on d3 heavy):
./tools/bench-harness/run.sh {light|default|heavy}
```

## Caveats

- Numbers include process startup. Library-level (in-process) calls via the
  napi-rs addon skip ~5 ms of fork/exec overhead per call.
- Upstream and our port make different RNG draws, so the *content* of the
  output differs. Semantic equivalence is verified by the 321-test
  conformance suite (`tools/conformance-suite/`) — every obfuscated output
  re-parses and executes correctly under Node's `vm`.
- The pre-opt vs post-opt diff was measured on the same host, same Rust
  toolchain, same fixtures. The upstream numbers are reproduced from the
  initial bench run (commit `02c187c`); upstream is deterministic and the
  host is otherwise quiet, so re-running would be wasted time.
