#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::doc_markdown)]
//! Parity sweep — runs the Rust obfuscator across every fixture × option-set combination
//! and asserts each output is structurally valid (re-parses cleanly under oxc).
//!
//! ## Why not byte-equal against upstream?
//!
//! Byte-exact parity with the npm `javascript-obfuscator` package is unachievable by
//! design:
//!
//! - We use `ChaCha20Rng`; upstream uses a different RNG. Even with identical seeds the
//!   call site / array-index streams diverge.
//! - oxc's codegen and escodegen make different style choices (backticks vs single
//!   quotes, `obj.foo` vs `obj['foo']`, the exact shape of the array-rotation IIFE).
//!
//! What we *can* guarantee, and verify here, is **structural validity**: every
//! transform's output must re-parse as valid JavaScript. The behavioral parity check
//! (does the output actually execute equivalently?) lives in
//! `tools/conformance-suite/` which runs each output through Node's `vm` — 321 tests
//! covering every option × every fixture × API surface × determinism.
//!
//! This file is the Rust-side correctness gate; the conformance suite is the
//! behavioral gate. Both must pass before a release.
//!
//! Heavy tests are gated behind `#[ignore]` so a normal `cargo test` is fast.
//! Run the full suite with: `cargo test --workspace --test parity -- --include-ignored`.

use std::fs;
use std::path::{Path, PathBuf};

use obscura_core::{obfuscate, ObfuscatorOptions};
use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_span::SourceType;
use serde_json::{json, Value};

fn workspace_root() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest.parent().and_then(Path::parent).unwrap_or(&manifest).to_path_buf()
}

fn corpus_files() -> Vec<PathBuf> {
    let root = workspace_root().join("fixtures/corpus");
    let mut out = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().and_then(|e| e.to_str()) == Some("js") {
                out.push(p);
            }
        }
    }
    walk(&root, &mut out);
    out.sort();
    out
}

/// One row per upstream option set we want to cover. `(name, options_json)`.
/// camelCase keys match `ObfuscatorOptions`'s serde layout.
fn option_sets() -> Vec<(&'static str, Value)> {
    vec![
        ("identity",         json!({ "seed": 1, "compact": true, "simplify": false, "stringArray": false })),
        ("compact-only",     json!({ "seed": 1, "compact": true })),
        ("default",          json!({ "seed": 1 })),
        ("string-array",     json!({ "seed": 1, "stringArray": true, "stringArrayThreshold": 1, "simplify": false })),
        ("rename-hex",       json!({ "seed": 1, "identifierNamesGenerator": "hexadecimal", "renameGlobals": true, "stringArray": false, "simplify": false })),
        ("rename-mangled",   json!({ "seed": 1, "identifierNamesGenerator": "mangled", "renameGlobals": true, "stringArray": false, "simplify": false })),
        ("dead-code",        json!({ "seed": 1, "deadCodeInjection": true, "deadCodeInjectionThreshold": 1, "stringArray": false, "simplify": false })),
        ("cff",              json!({ "seed": 1, "controlFlowFlattening": true, "controlFlowFlatteningThreshold": 1, "stringArray": false, "simplify": false })),
        ("split-strings",    json!({ "seed": 1, "splitStrings": true, "splitStringsChunkLength": 4, "stringArray": false, "simplify": false })),
        ("numbers-expr",     json!({ "seed": 1, "numbersToExpressions": true, "stringArray": false, "simplify": false })),
        ("unicode-escape",   json!({ "seed": 1, "unicodeEscapeSequence": true, "stringArray": false, "simplify": false })),
        ("self-defending",   json!({ "seed": 1, "selfDefending": true, "stringArray": false, "simplify": false })),
        ("disable-console",  json!({ "seed": 1, "disableConsoleOutput": true, "stringArray": false, "simplify": false })),
        ("transform-keys",   json!({ "seed": 1, "transformObjectKeys": true, "stringArray": false, "simplify": false })),
        ("rename-props",     json!({ "seed": 1, "renameProperties": true, "stringArray": false, "simplify": false })),
        ("everything-on",    json!({
            "seed": 1, "compact": true,
            "stringArray": true, "stringArrayThreshold": 1, "stringArrayRotate": true, "stringArrayShuffle": true,
            "stringArrayIndexShift": true, "stringArrayCallsTransform": true, "stringArrayWrappersCount": 2,
            "stringArrayEncoding": ["base64"],
            "identifierNamesGenerator": "hexadecimal", "renameGlobals": true, "renameProperties": true,
            "numbersToExpressions": true, "splitStrings": true, "splitStringsChunkLength": 4,
            "transformObjectKeys": true,
            "controlFlowFlattening": true, "controlFlowFlatteningThreshold": 1,
            "deadCodeInjection": true, "deadCodeInjectionThreshold": 1,
            "selfDefending": true,
            "unicodeEscapeSequence": true,
            "simplify": false
        })),
    ]
}

fn reparses(code: &str) -> Result<(), String> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, code, SourceType::default()).parse();
    if parsed.errors.is_empty() {
        Ok(())
    } else {
        Err(parsed.errors.iter().map(std::string::ToString::to_string).collect::<Vec<_>>().join("; "))
    }
}

#[test]
fn parity_smoke() {
    let root = workspace_root();
    let trivial = root.join("fixtures/corpus/trivial/hello.js");
    if !trivial.exists() {
        return;
    }
    let src = fs::read_to_string(&trivial).expect("read fixture");
    let mut opts = ObfuscatorOptions::default();
    opts.seed = 1;
    let out = obfuscate(&src, opts).expect("obfuscate");
    assert!(!out.code.is_empty());
    reparses(&out.code).expect("output re-parses");
}

/// Full sweep: every fixture × every option set produces output that re-parses cleanly.
/// `#[ignore]`'d so the default `cargo test` stays fast; the parity CI job runs with
/// `--include-ignored`.
#[test]
#[ignore = "full sweep — run via parity CI job"]
fn parity_outputs_reparse() {
    let mut failures: Vec<String> = Vec::new();
    let mut checked: usize = 0;

    for fixture in corpus_files() {
        let rel = fixture.strip_prefix(workspace_root().join("fixtures/corpus"))
            .expect("strip prefix")
            .to_path_buf();
        let src = fs::read_to_string(&fixture).expect("read fixture");

        for (set_name, opts_json) in option_sets() {
            let opts: ObfuscatorOptions =
                serde_json::from_value(opts_json.clone()).expect("option set deserializes");
            match obfuscate(&src, opts) {
                Ok(out) => {
                    if let Err(e) = reparses(&out.code) {
                        failures.push(format!(
                            "[{set_name}] {rel:?}: output failed to re-parse\n  error: {e}\n  code: {}",
                            out.code.chars().take(200).collect::<String>(),
                        ));
                    } else {
                        checked += 1;
                    }
                }
                Err(e) => {
                    // Empty fixtures may produce empty output — only treat hard errors as
                    // failures.
                    if !src.trim().is_empty() {
                        failures.push(format!("[{set_name}] {rel:?}: obfuscate error: {e}"));
                    }
                }
            }
        }
    }

    eprintln!("parity: {checked} (fixture × set) pairs re-parsed cleanly, {} failed", failures.len());
    if !failures.is_empty() {
        for f in &failures {
            eprintln!("{f}");
        }
        panic!("{} parity failures", failures.len());
    }
}
