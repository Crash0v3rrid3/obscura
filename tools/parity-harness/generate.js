#!/usr/bin/env node
// Generate goldens by running upstream javascript-obfuscator against every fixture
// with every registered option-set, writing outputs to fixtures/golden/<set>/<path>.js.
//
// Usage:
//   node generate.js --all                 # regenerate everything
//   node generate.js --set default         # one option set
//   node generate.js --fixture path.js --set string-array
//   node generate.js --fixture path.js --options '{"seed":1,...}' --out /tmp/out.js

import { readFileSync, writeFileSync, mkdirSync, existsSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { argv } from 'node:process';
import { glob } from 'node:fs/promises'; // node 22+; node 20 fallback below
import JavaScriptObfuscator from 'javascript-obfuscator';

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = resolve(HERE, '../..');
const CORPUS = join(ROOT, 'fixtures/corpus');
const GOLDEN = join(ROOT, 'fixtures/golden');

// Option sets to generate. Each transform enables ONLY itself (plus required
// dependencies) so per-transform parity tests are isolated.
// Seed is always pinned to 1 for determinism.
const OPTION_SETS = {
  default: { seed: 1 },
  'string-array-only': {
    seed: 1, compact: true, stringArray: true, stringArrayThreshold: 1,
    controlFlowFlattening: false, deadCodeInjection: false, simplify: false,
    renameGlobals: false,
  },
  'string-array-base64': {
    seed: 1, compact: true, stringArray: true, stringArrayThreshold: 1,
    stringArrayEncoding: ['base64'], simplify: false,
  },
  'string-array-rc4': {
    seed: 1, compact: true, stringArray: true, stringArrayThreshold: 1,
    stringArrayEncoding: ['rc4'], simplify: false,
  },
  'rename-identifiers-hex': {
    seed: 1, compact: true, identifierNamesGenerator: 'hexadecimal-number',
    renameGlobals: false, stringArray: false, simplify: false,
  },
  'rename-identifiers-mangled': {
    seed: 1, compact: true, identifierNamesGenerator: 'mangled',
    renameGlobals: false, stringArray: false, simplify: false,
  },
  'control-flow-flattening': {
    seed: 1, compact: true, controlFlowFlattening: true,
    controlFlowFlatteningThreshold: 1, stringArray: false, simplify: false,
  },
  'dead-code-injection': {
    seed: 1, compact: true, deadCodeInjection: true,
    deadCodeInjectionThreshold: 1, stringArray: false, simplify: false,
  },
  'self-defending': { seed: 1, compact: true, selfDefending: true, stringArray: false, simplify: false },
  'debug-protection': { seed: 1, compact: true, debugProtection: true, stringArray: false, simplify: false },
  'disable-console': { seed: 1, compact: true, disableConsoleOutput: true, stringArray: false, simplify: false },
  'unicode-escape': { seed: 1, compact: true, unicodeEscapeSequence: true, stringArray: false, simplify: false },
  'numbers-to-expressions': {
    seed: 1, compact: true, numbersToExpressions: true, stringArray: false, simplify: false,
  },
  'split-strings': {
    seed: 1, compact: true, splitStrings: true, splitStringsChunkLength: 3,
    stringArray: false, simplify: false,
  },
  'high-obfuscation': { seed: 1, optionsPreset: 'high-obfuscation' },
};

function parseArgs() {
  const out = { all: false, set: null, fixture: null, options: null, output: null };
  for (let i = 2; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--all') out.all = true;
    else if (a === '--set') out.set = argv[++i];
    else if (a === '--fixture') out.fixture = argv[++i];
    else if (a === '--options') out.options = JSON.parse(argv[++i]);
    else if (a === '--out') out.output = argv[++i];
    else throw new Error(`unknown arg: ${a}`);
  }
  return out;
}

async function collectFixtures() {
  // Use globby-style scan that works on node 20+ via fs/promises.glob (node 22+).
  // Fallback to a recursive scan for older node.
  try {
    const acc = [];
    for await (const f of glob('**/*.js', { cwd: CORPUS })) acc.push(f);
    return acc;
  } catch {
    const { readdirSync, statSync } = await import('node:fs');
    const walk = (d, prefix = '') => {
      const out = [];
      for (const ent of readdirSync(d)) {
        const full = join(d, ent);
        const rel = prefix ? join(prefix, ent) : ent;
        if (statSync(full).isDirectory()) out.push(...walk(full, rel));
        else if (ent.endsWith('.js')) out.push(rel);
      }
      return out;
    };
    return walk(CORPUS);
  }
}

function obfuscate(source, options) {
  return JavaScriptObfuscator.obfuscate(source, options).getObfuscatedCode();
}

async function main() {
  const args = parseArgs();

  // One-off mode (used by verify-parity.md for debugging a single failure).
  if (args.fixture && args.options) {
    const source = readFileSync(args.fixture, 'utf8');
    const out = obfuscate(source, args.options);
    if (args.output) {
      mkdirSync(dirname(args.output), { recursive: true });
      writeFileSync(args.output, out);
      console.log(`wrote ${args.output}`);
    } else {
      process.stdout.write(out);
    }
    return;
  }

  const sets = args.set ? [args.set] : args.all ? Object.keys(OPTION_SETS) : ['default'];
  const fixtures = await collectFixtures();
  if (!fixtures.length) {
    console.error('no fixtures found under', CORPUS);
    process.exit(1);
  }
  console.log(`generating ${sets.length} set(s) × ${fixtures.length} fixture(s)`);

  let count = 0;
  for (const setName of sets) {
    const opts = OPTION_SETS[setName];
    if (!opts) {
      console.error(`unknown option set: ${setName}`);
      process.exit(1);
    }
    for (const fx of fixtures) {
      const src = readFileSync(join(CORPUS, fx), 'utf8');
      let result;
      try {
        result = obfuscate(src, opts);
      } catch (e) {
        console.error(`  ✗ ${setName}/${fx}: ${e.message}`);
        continue;
      }
      const outPath = join(GOLDEN, setName, fx);
      mkdirSync(dirname(outPath), { recursive: true });
      writeFileSync(outPath, result);
      count++;
    }
    console.log(`  ✓ ${setName}`);
  }
  console.log(`wrote ${count} golden files`);
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
