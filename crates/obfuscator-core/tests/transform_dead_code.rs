#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::doc_markdown)]
//! Integration tests for dead-code-injection.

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
    o.string_array = false;
    o.dead_code_injection = true;
    o.dead_code_injection_threshold = 1.0;
    o
}

fn re_parses(code: &str) -> bool {
    let allocator = Allocator::default();
    Parser::new(&allocator, code, SourceType::default()).parse().errors.is_empty()
}

#[test]
fn injects_into_function_bodies() {
    let src = "function f(a,b){const s=a+b;return s;}f(1,2);";
    let out = obfuscate(src, base()).expect("obfuscate");
    // An opaque-false if-block appears in the body.
    assert!(out.code.contains("if("), "expected if-block injection: {}", out.code);
    assert!(out.code.contains("==="), "expected strict-equal comparison: {}", out.code);
    assert!(re_parses(&out.code));
}

#[test]
fn disabled_no_injection() {
    let mut o = base();
    o.dead_code_injection = false;
    let src = "function f(a,b){const s=a+b;return s;}";
    let out = obfuscate(src, o).expect("obfuscate");
    assert!(!out.code.contains("if("), "no injection expected: {}", out.code);
}

#[test]
fn threshold_zero_skips_injection() {
    let mut o = base();
    o.dead_code_injection_threshold = 0.0;
    let src = "function f(a,b){const s=a+b;return s;}";
    let out = obfuscate(src, o).expect("obfuscate");
    // At threshold=0 we never inject.
    assert!(!out.code.contains("if(`"), "threshold=0 should skip: {}", out.code);
}

#[test]
fn skips_single_statement_blocks() {
    // A function with only ONE statement is below the min-size we inject into.
    let src = "function f(){return 1;}f();";
    let out = obfuscate(src, base()).expect("obfuscate");
    // The function body has 1 statement so no injection should happen there.
    // (Top-level program body has 2 statements so an injection at the program top is allowed.)
    let body =
        out.code.split("function f(){").nth(1).and_then(|s| s.split('}').next()).unwrap_or("");
    assert!(!body.contains("if("), "single-stmt body should be untouched: {}", out.code);
}

#[test]
fn deterministic_given_seed() {
    let a = obfuscate("function f(a,b){const s=a+b;return s;}f(1,2);", base()).expect("a");
    let b = obfuscate("function f(a,b){const s=a+b;return s;}f(1,2);", base()).expect("b");
    assert_eq!(a.code, b.code, "same seed should produce identical output");
}
