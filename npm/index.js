// Loader for the native addon. In a published npm package the prebuilt
// `.node` binary is placed next to this file by `napi build`. For local
// development we additionally fall back to the workspace `target/release`
// (or `target/debug`) artifact so `node test/smoke.test.js` Just Works
// after `cargo build -p obfuscator-napi --release`.

'use strict';

const fs = require('fs');
const path = require('path');
const { platform, arch } = process;

function tryRequire(p) {
  try {
    return require(p);
  } catch (err) {
    if (err && err.code === 'MODULE_NOT_FOUND' && err.message.includes(p)) {
      return null;
    }
    if (err && (err.code === 'ERR_DLOPEN_FAILED' || err.code === 'MODULE_NOT_FOUND')) {
      return null;
    }
    // Real load error — surface it.
    throw err;
  }
}

function loadNative() {
  // 1. Look for a triple-named prebuilt next to this file: obfuscator.<triple>.node
  const here = __dirname;
  const localCandidates = fs
    .readdirSync(here)
    .filter((f) => f.startsWith('obfuscator.') && f.endsWith('.node'))
    .map((f) => path.join(here, f));

  for (const candidate of localCandidates) {
    const mod = tryRequire(candidate);
    if (mod) return mod;
  }

  // 2. Generic name `obfuscator.node` (single-platform install).
  const generic = path.join(here, 'obfuscator.node');
  if (fs.existsSync(generic)) {
    const mod = tryRequire(generic);
    if (mod) return mod;
  }

  // 3. Dev fallback: workspace target dir cdylib output. Node only honors the
  // `.node` extension via `require`, so we symlink the freshly-built cdylib
  // into a sibling `obfuscator.node` next to this file on first load.
  const ext = platform === 'darwin' ? 'dylib' : platform === 'win32' ? 'dll' : 'so';
  const prefix = platform === 'win32' ? '' : 'lib';
  const fname = `${prefix}obfuscator_napi.${ext}`;
  const devCandidates = [
    path.resolve(here, '..', 'target', 'release', fname),
    path.resolve(here, '..', 'target', 'debug', fname),
  ];
  for (const candidate of devCandidates) {
    if (fs.existsSync(candidate)) {
      // Must copy, not symlink — Node's loader resolves symlinks before
      // extension dispatch, so a `.node` symlink to `libfoo.dylib` is loaded
      // as JS and fails with `Invalid or unexpected token`.
      const linked = path.join(here, 'obfuscator.node');
      try {
        if (fs.existsSync(linked) || fs.lstatSync(linked, { throwIfNoEntry: false })) {
          fs.unlinkSync(linked);
        }
      } catch {
        /* ignore */
      }
      try {
        fs.copyFileSync(candidate, linked);
      } catch {
        // surface a clear error below
      }
      const mod = tryRequire(linked);
      if (mod) return mod;
    }
  }

  throw new Error(
    `Failed to load native addon for ${platform}-${arch}. ` +
      `Tried: ${[...localCandidates, generic, ...devCandidates].join(', ')}. ` +
      `Build it with \`cargo build -p obfuscator-napi --release\` or \`npm run build\`.`,
  );
}

const native = loadNative();

module.exports = {
  obfuscate: native.obfuscate,
  obfuscateMultiple: native.obfuscateMultiple,
  ObfuscationResult: native.ObfuscationResult,
  // Default export for `import JavaScriptObfuscator from 'rust-javascript-obfuscator'`.
  default: native,
};
module.exports.default = module.exports;
