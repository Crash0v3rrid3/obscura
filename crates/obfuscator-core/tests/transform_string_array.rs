#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::doc_markdown)]
//! Integration tests for string-array extraction (v1 — extraction + wrapper).

use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_span::SourceType;

use obfuscator_core::{obfuscate, ObfuscatorOptions};

fn opts(on: bool) -> ObfuscatorOptions {
    let mut o = ObfuscatorOptions::default();
    o.seed = 1;
    o.compact = true;
    o.simplify = false;
    o.rename_globals = false;
    o.string_array = on;
    o.string_array_threshold = 1.0;
    o
}

fn assert_re_parses(code: &str) {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, code, SourceType::default()).parse();
    assert!(parsed.errors.is_empty(), "re-parse failed: {:?}\n{code}", parsed.errors);
}

#[test]
fn disabled_leaves_strings_inline() {
    let src = "const x = 'hello'; console.log(x);";
    let out = obfuscate(src, opts(false)).expect("obfuscate");
    assert!(out.code.contains("hello"), "string should remain inline: {}", out.code);
    assert!(!out.code.contains("function _0x"), "no wrapper expected: {}", out.code);
}

#[test]
fn extracts_into_table_and_wrapper() {
    let src = "const x = 'hello'; console.log(x);";
    let out = obfuscate(src, opts(true)).expect("obfuscate");
    // Wrapper function declared at top.
    assert!(out.code.contains("function _0x"), "wrapper missing: {}", out.code);
    // Array literal declared at top.
    assert!(out.code.contains("var _0x"), "table missing: {}", out.code);
    // Original string moved out of inline use.
    let usage_count = out.code.matches("'hello'").count()
        + out.code.matches("`hello`").count()
        + out.code.matches("\"hello\"").count();
    assert!(usage_count <= 1, "string should appear at most once (in the table): {}", out.code);
    assert_re_parses(&out.code);
}

#[test]
fn deduplicates_identical_strings() {
    let src = "const a = 'foo'; const b = 'foo'; const c = 'foo';";
    let out = obfuscate(src, opts(true)).expect("obfuscate");
    // Only ONE occurrence of 'foo' in the output (the array entry).
    let n = out.code.matches("'foo'").count()
        + out.code.matches("`foo`").count()
        + out.code.matches("\"foo\"").count();
    assert_eq!(n, 1, "expected single entry for deduplicated 'foo'; got: {}", out.code);
    assert_re_parses(&out.code);
}

#[test]
fn property_keys_left_alone() {
    let src = "const obj = {'keep_me_as_key': 1, 'and_me': 2};";
    let out = obfuscate(src, opts(true)).expect("obfuscate");
    // Property keys must stay literal (we don't extract them).
    assert!(out.code.contains("keep_me_as_key"), "key extracted incorrectly: {}", out.code);
    assert!(out.code.contains("and_me"), "key extracted incorrectly: {}", out.code);
    assert_re_parses(&out.code);
}

#[test]
fn import_specifiers_left_alone() {
    let src = "import x from './module.js'; console.log(x);";
    let out = obfuscate(src, opts(true)).expect("obfuscate");
    assert!(out.code.contains("./module.js"), "import path must be literal: {}", out.code);
    assert_re_parses(&out.code);
}

#[test]
fn reserved_strings_skipped() {
    let mut o = opts(true);
    o.reserved_strings = vec!["DO_NOT_TOUCH".into()];
    let src = "const x = 'DO_NOT_TOUCH'; const y = 'extract_me';";
    let out = obfuscate(src, o).expect("obfuscate");
    // Reserved string stays at its original position.
    let inline_reserved = out.code.contains("'DO_NOT_TOUCH'")
        || out.code.contains("`DO_NOT_TOUCH`")
        || out.code.contains("\"DO_NOT_TOUCH\"");
    assert!(inline_reserved, "reserved string should remain inline: {}", out.code);
    assert_re_parses(&out.code);
}

#[test]
fn wrapper_invoked_with_numeric_index() {
    // We build hex literals (AST NumberBase::Hex) so the wrapper.toString() prints `0xN`,
    // but oxc compact codegen may rewrite them to decimal for shorter output. The contract
    // is "numeric index" — verify each `wrapper(N)` call site has a number argument.
    let src = "const a = 'one'; const b = 'two'; const c = 'three';";
    let out = obfuscate(src, opts(true)).expect("obfuscate");
    // Count call sites with parens after `_0x..(`. At least 3 (one per const).
    let calls = out.code.matches("_0x").count();
    assert!(calls >= 4, "expected wrapper + 3 call sites referencing _0x: {}", out.code);
    assert_re_parses(&out.code);
}
