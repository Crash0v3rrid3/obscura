#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::doc_markdown)]
//! Control-flow flattening integration tests.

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
    o.control_flow_flattening = true;
    o.control_flow_flattening_threshold = 1.0;
    o
}

fn re_parses(code: &str) -> bool {
    let allocator = Allocator::default();
    Parser::new(&allocator, code, SourceType::default()).parse().errors.is_empty()
}

#[test]
fn injects_dispatch_table_per_function() {
    let src = "function f(a,b){return a+b;}";
    let out = obfuscate(src, base()).expect("obfuscate");
    // Dispatch table declared inside the function body.
    assert!(
        out.code.contains("var _0x") && out.code.contains("function(a,b)"),
        "expected dispatch table: {}",
        out.code
    );
    assert!(re_parses(&out.code));
}

#[test]
fn deduplicates_by_operator() {
    let src = "function f(a,b,c,d){return a+b+c+d;}";
    let out = obfuscate(src, base()).expect("obfuscate");
    // One entry for `+`, not three.
    let entries = out.code.matches("function(a,b)").count();
    assert_eq!(entries, 1, "expected single dispatch entry for repeated +: {}", out.code);
    assert!(re_parses(&out.code));
}

#[test]
fn disabled_no_dispatch_emitted() {
    let mut o = base();
    o.control_flow_flattening = false;
    let out = obfuscate("function f(a,b){return a+b;}", o).expect("obfuscate");
    assert!(!out.code.contains("function(a,b)"), "no dispatch when off: {}", out.code);
}

#[test]
fn threshold_zero_skips() {
    let mut o = base();
    o.control_flow_flattening_threshold = 0.0;
    let out = obfuscate("function f(a,b){return a+b;}", o).expect("obfuscate");
    assert!(!out.code.contains("function(a,b)"), "threshold=0 should skip: {}", out.code);
}

#[test]
fn nested_functions_get_independent_tables() {
    let src = "function outer(a,b){function inner(x,y){return x*y;}return inner(a+b,2);}";
    let out = obfuscate(src, base()).expect("obfuscate");
    // Two dispatch tables emitted — one per function.
    let tables = out.code.matches("var _0x").count();
    assert!(tables >= 2, "expected >=2 dispatch tables (outer + inner): {}", out.code);
    assert!(re_parses(&out.code));
}

#[test]
fn supported_operators_only() {
    // Logical operators (&&, ||) are NOT wrapped — their short-circuit semantics differ
    // from a plain function call.
    let src = "function f(a,b){return a && b;}";
    let out = obfuscate(src, base()).expect("obfuscate");
    assert!(out.code.contains("&&"), "&& should not be wrapped: {}", out.code);
    assert!(re_parses(&out.code));
}
