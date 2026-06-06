# Performance — current state vs upstream

Wall-clock comparison of `rust-javascript-obfuscator` (this repo) vs
[`javascript-obfuscator`](https://www.npmjs.com/package/javascript-obfuscator)
**4.1.1** running on seven minified bundles pulled from public CDNs:

| Library | URL | Size |
|---|---|---|
| axios | `cdnjs.cloudflare.com/.../axios/1.7.2/axios.min.js` | 51 KB |
| d3 | `cdnjs.cloudflare.com/.../d3/7.9.0/d3.min.js` | 273 KB |
| jQuery | `cdnjs.cloudflare.com/.../jquery/3.7.1/jquery.min.js` | 86 KB |
| lodash | `cdnjs.cloudflare.com/.../lodash.js/4.17.21/lodash.min.js` | 71 KB |
| moment | `cdnjs.cloudflare.com/.../moment.js/2.30.1/moment.min.js` | 58 KB |
| React | `cdnjs.cloudflare.com/.../react/18.3.1/umd/react.production.min.js` | 11 KB |
| Vue | `cdnjs.cloudflare.com/.../vue/3.4.27/vue.global.prod.min.js` | 141 KB |

Both implementations are invoked end-to-end (process spawn + read + obfuscate
+ write). 5 measured runs each + 1 warmup, via
[`hyperfine`](https://github.com/sharkdp/hyperfine). Process startup is
included to keep the comparison fair — the Rust CLI pays the same cost.

Host: macOS aarch64 (Darwin 24.6.0), Rust 1.96, Node 24.

## Results

### Light preset
`compact: true` only. No string array, no rename, no helpers. The cheapest
useful configuration.

| Fixture | Size | Ours (mean) | Upstream (mean) | Speedup |
|---|---:|---:|---:|---:|
| axios.min.js | 51 KB | **18.9 ms** | 1,746.7 ms | **92×** |
| d3.min.js | 273 KB | **209.3 ms** | 14,214.6 ms | **68×** |
| jquery.min.js | 86 KB | **23.9 ms** | 1,480.4 ms | **62×** |
| lodash.min.js | 71 KB | **34.4 ms** | 1,436.3 ms | **42×** |
| moment.min.js | 58 KB | **18.8 ms** | 1,477.5 ms | **79×** |
| react.production.min.js | 11 KB | **13.8 ms** | 659.9 ms | **48×** |
| vue.global.prod.min.js | 141 KB | **44.9 ms** | 3,479.8 ms | **78×** |

### Default preset
Upstream's stock options (string array on, rotate/shuffle/calls-transform
enabled by default).

| Fixture | Size | Ours (mean) | Upstream (mean) | Speedup |
|---|---:|---:|---:|---:|
| axios.min.js | 51 KB | **17.0 ms** | 2,367.6 ms | **139×** |
| d3.min.js | 273 KB | **514.9 ms** | 16,469.4 ms | **32×** |
| jquery.min.js | 86 KB | **26.6 ms** | 2,450.4 ms | **92×** |
| lodash.min.js | 71 KB | **56.4 ms** | 2,168.7 ms | **39×** |
| moment.min.js | 58 KB | **39.8 ms** | 1,934.2 ms | **49×** |
| react.production.min.js | 11 KB | **10.6 ms** | 986.2 ms | **93×** |
| vue.global.prod.min.js | 141 KB | **117.9 ms** | 4,927.8 ms | **42×** |

### Heavy preset
Every transform enabled at maximum threshold: string array + base64 + rotate
+ shuffle + index-shift + calls-transform, identifier renaming (hex,
including globals), property renaming, numbers-to-expressions, split-strings,
transform-object-keys, control-flow flattening, dead-code injection,
self-defending, unicode escape.

| Fixture | Size | Ours (mean) | Upstream (mean) | Speedup |
|---|---:|---:|---:|---:|
| axios.min.js | 51 KB | **28.1 ms** | 6,128.9 ms | **218×** |
| d3.min.js | 273 KB | **501.8 ms** | 193,934.3 ms | **387×** |
| jquery.min.js | 86 KB | **71.6 ms** | 12,118.6 ms | **169×** |
| lodash.min.js | 71 KB | **60.7 ms** | 14,464.8 ms | **238×** |
| moment.min.js | 58 KB | **40.4 ms** | 8,572.6 ms | **212×** |
| react.production.min.js | 11 KB | **10.4 ms** | 1,996.2 ms | **192×** |
| vue.global.prod.min.js | 141 KB | **97.6 ms** | 28,612.8 ms | **293×** |

## Headline numbers

- **Median speedup (heavy preset): ~218×.** d3 obfuscation drops from
  **3 min 14 s → 502 ms**. lodash drops from **14.5 s → 61 ms**.
- **Throughput, heavy preset:** the Rust port sustains **0.5–1.5 MB/s** of
  obfuscated output across the corpus; upstream sustains **3–80 KB/s** on
  the same files.
- The speedup widens with input size and with the number of enabled
  transforms — both directions where upstream's parse/codegen cost
  dominates while our oxc-backed pipeline scales nearly linearly.

## What this is measuring

End-to-end wall-clock from process spawn to output written, including:

- Reading the input file from disk.
- Parsing JavaScript.
- Building scope/symbol info (`oxc_semantic` on our side, `eslint-scope` on
  upstream).
- Running every enabled transform.
- Code generation.
- Writing output to disk.

We do **not** subtract Node.js startup from upstream's number; it's a real
cost users pay on every invocation. The Rust binary's startup cost is
comparable (low millisecond range) and is also included.

## Reproducing

```bash
cd tools/bench-harness
npm install           # installs upstream once
./run.sh light        # ~30s
./run.sh default      # ~2 min
./run.sh heavy        # ~5 min — large fixtures hit minutes per upstream run
```

Outputs land in `tools/bench-harness/results-<preset>.txt`. Fixtures are
under `tools/bench-harness/corpus/` and are pinned in the script via
`curl` URLs at the top of this document.

## Caveats

- These numbers are end-to-end; library-level (in-process) calls would be
  faster still because they skip process startup. The napi-rs addon
  measured separately runs ~5 ms faster per call than the CLI for small
  inputs (no fork/exec overhead).
- Upstream and our port make different RNG draws, so the *content* of the
  output differs. We've verified semantic equivalence: each obfuscated
  output re-parses and executes correctly in Node (`tools/conformance-suite`,
  321 tests).
- The d3-heavy upstream number (193 s) is real — that's what users would
  observe in CI today.
