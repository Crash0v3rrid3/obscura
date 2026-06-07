// Loader for the native addon. In a published npm package the prebuilt
// `.node` binary is placed next to this file by `napi build`. For local
// development we additionally fall back to the workspace `target/release`
// (or `target/debug`) artifact so `node test/smoke.test.js` Just Works
// after `cargo build -p obscura-napi --release`.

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

function platformTriple() {
  const archMap = { x64: 'x86_64', arm64: 'aarch64' };
  const sysMap = {
    darwin: 'apple-darwin',
    linux: 'unknown-linux-gnu',
    win32: 'pc-windows-msvc',
  };
  const a = archMap[arch];
  const s = sysMap[platform];
  if (!a || !s) return null;
  return `${a}-${s}`;
}

function loadNative() {
  const here = __dirname;

  // 1. Preferred: the prebuilt matching this host's triple.
  const triple = platformTriple();
  if (triple) {
    const target = path.join(here, `obscura.${triple}.node`);
    if (fs.existsSync(target)) {
      const mod = tryRequire(target);
      if (mod) return mod;
    }
  }

  // 2. Any other triple-named prebuilt next to this file (best-effort fallback).
  const localCandidates = fs
    .readdirSync(here)
    .filter((f) => f.startsWith('obscura.') && f.endsWith('.node') && f !== 'obscura.node')
    .map((f) => path.join(here, f));

  for (const candidate of localCandidates) {
    const mod = tryRequire(candidate);
    if (mod) return mod;
  }

  // 2. Generic name `obscura.node` (single-platform install).
  const generic = path.join(here, 'obscura.node');
  if (fs.existsSync(generic)) {
    const mod = tryRequire(generic);
    if (mod) return mod;
  }

  // 3. Dev fallback: workspace target dir cdylib output. Node only honors the
  // `.node` extension via `require`, so we symlink the freshly-built cdylib
  // into a sibling `obscura.node` next to this file on first load.
  const ext = platform === 'darwin' ? 'dylib' : platform === 'win32' ? 'dll' : 'so';
  const prefix = platform === 'win32' ? '' : 'lib';
  const fname = `${prefix}obscura_napi.${ext}`;
  const devCandidates = [
    path.resolve(here, '..', 'target', 'release', fname),
    path.resolve(here, '..', 'target', 'debug', fname),
  ];
  for (const candidate of devCandidates) {
    if (fs.existsSync(candidate)) {
      // Must copy, not symlink — Node's loader resolves symlinks before
      // extension dispatch, so a `.node` symlink to `libfoo.dylib` is loaded
      // as JS and fails with `Invalid or unexpected token`.
      const linked = path.join(here, 'obscura.node');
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
      `Build it with \`cargo build -p obscura-napi --release\` or \`npm run build\`.`,
  );
}

const native = loadNative();

module.exports = {
  obfuscate: native.obfuscate,
  obfuscateMultiple: native.obfuscateMultiple,
  ObfuscationResult: native.ObfuscationResult,
  // Default export for `import JavaScriptObfuscator from 'obscura'`.
  default: native,
};
module.exports.default = module.exports;
