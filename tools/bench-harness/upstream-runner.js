#!/usr/bin/env node
// Standalone upstream runner — reads source from argv[2], applies the option set named
// in argv[3] (see PRESETS in run.js), and writes obfuscated output to argv[4] (or /dev/null).
//
// Process startup is included in the measurement so the comparison is fair: our Rust CLI
// also pays its own startup cost on every invocation.

import { readFileSync, writeFileSync } from 'node:fs';
import JavaScriptObfuscator from 'javascript-obfuscator';

const [, , inputPath, presetName, outPath] = process.argv;
const PRESETS = {
  light: { seed: 1, compact: true, stringArray: false, simplify: false },
  default: { seed: 1 },
  heavy: {
    seed: 1,
    compact: true,
    stringArray: true,
    stringArrayThreshold: 1,
    stringArrayRotate: true,
    stringArrayShuffle: true,
    stringArrayEncoding: ['base64'],
    identifierNamesGenerator: 'hexadecimal',
    renameGlobals: true,
    numbersToExpressions: true,
    splitStrings: true,
    splitStringsChunkLength: 4,
    transformObjectKeys: true,
    controlFlowFlattening: true,
    controlFlowFlatteningThreshold: 1,
    deadCodeInjection: true,
    deadCodeInjectionThreshold: 1,
    selfDefending: true,
    unicodeEscapeSequence: true,
    simplify: false,
  },
};

const opts = PRESETS[presetName];
if (!opts) {
  console.error(`unknown preset: ${presetName}`);
  process.exit(1);
}
const src = readFileSync(inputPath, 'utf8');
const result = JavaScriptObfuscator.obfuscate(src, opts).getObfuscatedCode();
if (outPath && outPath !== '/dev/null') writeFileSync(outPath, result);
