#!/usr/bin/env bash
# Benchmark the Rust port against upstream javascript-obfuscator.
#
# Usage: ./run.sh [preset]
#   preset: light | default | heavy (default: default)

set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
PRESET="${1:-default}"

case "$PRESET" in
    light|default|heavy) ;;
    *) echo "Unknown preset: $PRESET. Use light, default, or heavy." >&2; exit 1 ;;
esac

echo "Building release binary…"
"$HOME/.cargo/bin/cargo" build --release -p obfuscator-cli --quiet --manifest-path "$ROOT/Cargo.toml"
CLI="$ROOT/target/release/obfuscator-cli"

# Match the upstream preset to a CLI config JSON.
case "$PRESET" in
    light)
        cat > "$HERE/_opts.json" <<'JSON'
{ "seed": 1, "compact": true, "stringArray": false, "simplify": false }
JSON
        ;;
    default)
        cat > "$HERE/_opts.json" <<'JSON'
{ "seed": 1 }
JSON
        ;;
    heavy)
        cat > "$HERE/_opts.json" <<'JSON'
{ "seed": 1, "compact": true, "stringArray": true, "stringArrayThreshold": 1,
  "stringArrayRotate": true, "stringArrayShuffle": true,
  "stringArrayEncoding": ["base64"], "identifierNamesGenerator": "hexadecimal",
  "renameGlobals": true, "numbersToExpressions": true,
  "splitStrings": true, "splitStringsChunkLength": 4, "transformObjectKeys": true,
  "controlFlowFlattening": true, "controlFlowFlatteningThreshold": 1,
  "deadCodeInjection": true, "deadCodeInjectionThreshold": 1,
  "selfDefending": true, "unicodeEscapeSequence": true, "simplify": false }
JSON
        ;;
esac

# Install upstream once if missing.
if [ ! -d "$HERE/node_modules/javascript-obfuscator" ]; then
    echo "Installing upstream javascript-obfuscator@4.1.1…"
    (cd "$HERE" && npm install --silent)
fi

CORPUS="$HERE/corpus"
RESULTS="$HERE/results-$PRESET.txt"
: > "$RESULTS"

echo
echo "Preset: $PRESET"
printf "%-32s %14s %14s %14s %10s\n" "fixture" "size" "ours (mean)" "upstream (mean)" "speedup"
printf "%-32s %14s %14s %14s %10s\n" "-------" "----" "-----------" "---------------" "-------"

for fx in "$CORPUS"/*.js; do
    name=$(basename "$fx")
    size=$(wc -c < "$fx" | tr -d ' ')
    size_kb=$(awk "BEGIN{printf \"%.1fK\", $size/1024}")
    out_ours="/tmp/bench-ours-$name"
    out_up="/tmp/bench-up-$name"
    hf_json=$("$HOME/.cargo/bin/hyperfine" --warmup 1 --runs 5 --export-json /tmp/hf.json --shell=none \
        "$CLI $fx -o $out_ours --config $HERE/_opts.json" \
        "node $HERE/upstream-runner.js $fx $PRESET $out_up" \
        2>/dev/null)
    # hyperfine JSON: results[0]=ours, results[1]=upstream
    ours_mean=$(python3 -c "import json;d=json.load(open('/tmp/hf.json'));print(f\"{d['results'][0]['mean']*1000:.1f}ms\")")
    up_mean=$(python3 -c "import json;d=json.load(open('/tmp/hf.json'));print(f\"{d['results'][1]['mean']*1000:.1f}ms\")")
    speedup=$(python3 -c "import json;d=json.load(open('/tmp/hf.json'));r=d['results'][1]['mean']/d['results'][0]['mean'];print(f'{r:.1f}x')")
    line=$(printf "%-32s %14s %14s %14s %10s" "$name" "$size_kb" "$ours_mean" "$up_mean" "$speedup")
    echo "$line"
    echo "$line" >> "$RESULTS"
done

echo
echo "Detailed results saved to: $RESULTS"
