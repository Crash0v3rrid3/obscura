#!/usr/bin/env bash
# Time only the Rust port against the bundled CDN corpus. For comparing different
# revisions of `obfuscator-cli` without re-running upstream every time.
#
# Usage: ./run-ours-only.sh [light|default|heavy] [output.csv]

set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
PRESET="${1:-light}"
OUTPUT="${2:-/dev/stdout}"

case "$PRESET" in
    light)   echo '{ "seed": 1, "compact": true, "stringArray": false, "simplify": false }' > "$HERE/_opts.json" ;;
    default) echo '{ "seed": 1 }' > "$HERE/_opts.json" ;;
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
    *) echo "Unknown preset: $PRESET" >&2; exit 1 ;;
esac

CLI="$ROOT/target/release/obfuscator-cli"

printf "preset=%s\n" "$PRESET"
printf "%-32s %14s %14s\n" "fixture" "size" "ours (mean)"
printf "%-32s %14s %14s\n" "-------" "----" "-----------"

for fx in "$HERE/corpus"/*.js; do
    name=$(basename "$fx")
    size=$(wc -c < "$fx" | tr -d ' ')
    size_kb=$(awk "BEGIN{printf \"%.1fK\", $size/1024}")
    out_ours="/tmp/bench-ours-$name"
    "$HOME/.cargo/bin/hyperfine" --warmup 1 --runs 5 \
        --export-json /tmp/hf-ours.json --shell=none \
        "$CLI $fx -o $out_ours --config $HERE/_opts.json" >/dev/null 2>&1
    mean=$(python3 -c "import json;d=json.load(open('/tmp/hf-ours.json'));print(f\"{d['results'][0]['mean']*1000:.1f}ms\")")
    printf "%-32s %14s %14s\n" "$name" "$size_kb" "$mean"
done
