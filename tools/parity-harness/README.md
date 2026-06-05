# parity-harness

Generates per-option-set goldens by running upstream `javascript-obfuscator`.

## Setup

```bash
npm install
```

## Use

```bash
# Regenerate ALL goldens (run after fixture changes or upstream version bump)
node generate.js --all

# Regenerate one option set
node generate.js --set string-array-only

# Debug a single fixture (used by verify-parity.md)
node generate.js --fixture ../../fixtures/corpus/trivial/hello.js \
                 --options '{"seed":1,"stringArray":true}' \
                 --out /tmp/upstream.js
```

## Adding an option set

Edit `OPTION_SETS` in `generate.js`. Pin `seed: 1`. Disable every transform you're not testing so the option set isolates one behavior.

After adding, regenerate goldens for that set and update `tests/parity.rs` to cover it.
