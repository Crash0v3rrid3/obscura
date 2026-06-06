// Minimal browser harness for the wasm build.
//
// Expects the `wasm-pack build --target web` output to be available at
// ../crates/obfuscator-wasm/pkg/. The build script lives at
// `crates/obfuscator-wasm/build-wasm.sh`.

import init, { obfuscate } from "../crates/obfuscator-wasm/pkg/obfuscator_wasm.js";

const $ = (id) => document.getElementById(id);
const sourceEl = $("source");
const optionsEl = $("options");
const outputEl = $("output");
const statusEl = $("status");
const runBtn = $("run");

function setStatus(msg, isError = false) {
  statusEl.textContent = msg;
  statusEl.classList.toggle("error", isError);
}

async function main() {
  try {
    await init();
    setStatus("wasm ready.");
    runBtn.disabled = false;
  } catch (err) {
    setStatus(`failed to load wasm: ${err}`, true);
    return;
  }

  runBtn.addEventListener("click", () => {
    const source = sourceEl.value;
    const optsRaw = optionsEl.value.trim();
    try {
      const t0 = performance.now();
      const result = obfuscate(source, optsRaw === "" ? undefined : optsRaw);
      const elapsed = (performance.now() - t0).toFixed(2);
      outputEl.textContent = result.code;
      setStatus(`obfuscated in ${elapsed} ms — ${result.code.length} bytes out.`);
    } catch (err) {
      outputEl.textContent = "";
      setStatus(`error: ${err.message ?? err}`, true);
    }
  });
}

main();
