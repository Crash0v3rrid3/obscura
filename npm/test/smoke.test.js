// Smoke test for the napi-rs native addon.
//
// Loads the addon, obfuscates a trivial program, executes the output in a
// sandboxed `vm` context, and asserts no throw plus the expected
// upstream-compatible ObfuscationResult surface.

'use strict';

const assert = require('assert');
const vm = require('vm');
const JavaScriptObfuscator = require('..');

function ok(cond, msg) {
  if (!cond) throw new Error('assertion failed: ' + msg);
  console.log('ok - ' + msg);
}

const source = 'const x = 1; const y = 2; if (x + y !== 3) throw new Error("bad");';

// --- obfuscate -------------------------------------------------------------
const result = JavaScriptObfuscator.obfuscate(source, { compact: true, seed: 1 });

ok(typeof result.getObfuscatedCode === 'function', 'result.getObfuscatedCode is a function');
ok(typeof result.getSourceMap === 'function', 'result.getSourceMap is a function');
ok(
  typeof result.getIdentifierNamesCache === 'function',
  'result.getIdentifierNamesCache is a function',
);

const code = result.getObfuscatedCode();
ok(typeof code === 'string' && code.length > 0, 'obfuscated code is a non-empty string');
ok(result.getSourceMap() === '', 'source map is empty when sourceMap option is off');

const cache = result.getIdentifierNamesCache();
ok(cache && typeof cache === 'object', 'identifier names cache is an object');

// Execute the obfuscated output in an isolated vm context — should not throw.
assert.doesNotThrow(() => {
  vm.runInNewContext(code, {});
}, 'obfuscated code executes cleanly');
console.log('ok - obfuscated code executes cleanly via vm.runInNewContext()');

// --- obfuscateMultiple -----------------------------------------------------
const multi = JavaScriptObfuscator.obfuscateMultiple(
  { a: 'const a = 1;', b: 'const b = 2;' },
  { compact: true, seed: 1 },
);
ok(multi && typeof multi === 'object', 'obfuscateMultiple returns an object');
ok(typeof multi.a.getObfuscatedCode() === 'string', 'multi.a is an ObfuscationResult');
ok(typeof multi.b.getObfuscatedCode() === 'string', 'multi.b is an ObfuscationResult');

// --- toString() ------------------------------------------------------------
ok(result.toString() === code, 'toString() matches getObfuscatedCode()');

console.log('\nAll smoke tests passed.');
