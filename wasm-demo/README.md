# wasm-demo

Browser harness for `rust-javascript-obfuscator`'s WebAssembly build.

## Build the wasm package

From the repo root:

```bash
cd crates/obfuscator-wasm
./build-wasm.sh           # emits pkg/  (target=web, default)
./build-wasm.sh --node    # emits pkg-node/ (target=nodejs)
./build-wasm.sh --all     # both
```

Requires:

- [`wasm-pack`](https://rustwasm.github.io/wasm-pack/) — `cargo install wasm-pack`.
- [`binaryen`'s `wasm-opt`](https://github.com/WebAssembly/binaryen) — optional but
  recommended; the script invokes `wasm-opt -Oz` when available.

## Serve the demo

Browsers refuse `file://` ES-module imports, so serve the repo root over HTTP.
Any static server works:

```bash
# from repo root
python3 -m http.server 8080
# then open http://localhost:8080/wasm-demo/
```

or

```bash
npx serve .
```

## What the page does

`index.html` wires a textarea, an options box (JSON matching `ObfuscatorOptions`),
and an **Obfuscate** button. `index.js` loads the wasm module from
`../crates/obfuscator-wasm/pkg/` and calls `obfuscate(source, optionsJson?)`,
rendering `result.code` into a `<pre>`.

The wasm exports two functions:

- `obfuscate(source, optionsJson?) -> { code, sourceMap, identifierNamesCache }`
- `obfuscate_to_string(source, optionsJson?) -> string`

Options use the upstream camelCase schema; see
`crates/obfuscator-core/src/options.rs` for the full list.

## Size budget

Release wasm targets < 5 MB compressed. The workspace release profile
(`lto = "fat"`, `codegen-units = 1`, `strip = "symbols"`, `panic = "abort"`) plus
`wasm-opt -Oz` does the heavy lifting.
