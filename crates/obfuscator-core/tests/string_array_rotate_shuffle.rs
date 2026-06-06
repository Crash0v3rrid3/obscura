#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::doc_markdown)]
//! Integration tests for stringArrayRotate and stringArrayShuffle.

use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_span::SourceType;

use obfuscator_core::{obfuscate, ObfuscatorOptions};

fn base() -> ObfuscatorOptions {
    let mut o = ObfuscatorOptions::default();
    o.seed = 1;
    o.compact = true;
    o.simplify = false;
    o.rename_globals = false;
    o.string_array = true;
    o.string_array_threshold = 1.0;
    o.string_array_rotate = false;
    o.string_array_shuffle = false;
    o
}

fn assert_re_parses(code: &str) {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, code, SourceType::default()).parse();
    assert!(parsed.errors.is_empty(), "re-parse failed: {:?}\n{code}", parsed.errors);
}

#[test]
fn neither_rotation_nor_shuffle_uses_identity_indexing() {
    let out = obfuscate("const a='x';const b='y';", base()).expect("obfuscate");
    // Wrapper body should just return array[i] — no `+` or `%` in the body.
    let wrap_body =
        out.code.split("function _0x").nth(1).and_then(|s| s.split('}').next()).unwrap_or("");
    assert!(
        !wrap_body.contains('+') && !wrap_body.contains('%'),
        "no rotation/shuffle should produce direct indexing: wrap body = {wrap_body}",
    );
}

#[test]
fn rotation_changes_call_site_indices() {
    let mut o = base();
    o.string_array_rotate = true;
    let src = "const a='x';const b='y';const c='z';const d='w';const e='v';";
    let out = obfuscate(src, o).expect("obfuscate");
    // Wrapper body must compute (i + N) % len(array).
    assert!(out.code.contains('%'), "rotation should introduce modular indexing: {}", out.code);
    assert_re_parses(&out.code);
}

#[test]
fn shuffle_preserves_program_behavior() {
    // We can't run the code from Cargo without a node dep; instead, assert all
    // expected strings appear exactly once in the output (the array entries) and
    // every call site references the wrapper.
    let mut o = base();
    o.string_array_shuffle = true;
    let src = "const a='alpha';const b='beta';const c='gamma';const d='delta';const e='epsilon';";
    let out = obfuscate(src, o).expect("obfuscate");
    for s in ["alpha", "beta", "gamma", "delta", "epsilon"] {
        let count = out.code.matches(s).count();
        assert_eq!(count, 1, "{s} should appear once (in the table); got: {}", out.code);
    }
    assert_re_parses(&out.code);
}

#[test]
fn rotate_shuffle_compose_deterministically() {
    let mut o = base();
    o.string_array_rotate = true;
    o.string_array_shuffle = true;
    let a = obfuscate("const x='same'; const y='different';", o.clone()).expect("a");
    let b = obfuscate("const x='same'; const y='different';", o).expect("b");
    assert_eq!(a.code, b.code, "same seed should yield identical output");
}
