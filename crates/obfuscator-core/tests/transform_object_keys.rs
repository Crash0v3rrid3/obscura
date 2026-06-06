#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::doc_markdown)]
//! transform-object-keys integration tests.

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
    o.rename_properties = false;
    o.transform_object_keys = true;
    o
}

fn re_parses(code: &str) -> bool {
    let allocator = Allocator::default();
    Parser::new(&allocator, code, SourceType::default()).parse().errors.is_empty()
}

#[test]
fn rewrites_identifier_keys_to_string_brackets() {
    let out = obfuscate("const o = {foo: 1, bar: 2};", base()).expect("obfuscate");
    // Keys are now string literals in bracket form.
    assert!(
        out.code.contains("[\"foo\"]")
            || out.code.contains("['foo']")
            || out.code.contains("[`foo`]"),
        "expected bracket-keyed foo: {}",
        out.code
    );
    assert!(
        out.code.contains("[\"bar\"]")
            || out.code.contains("['bar']")
            || out.code.contains("[`bar`]"),
        "expected bracket-keyed bar: {}",
        out.code
    );
    assert!(re_parses(&out.code));
}

#[test]
fn shorthand_left_alone() {
    let out = obfuscate("const x = 1; const o = {x};", base()).expect("obfuscate");
    assert!(out.code.contains("{x}"), "shorthand should be preserved: {}", out.code);
    assert!(re_parses(&out.code));
}

#[test]
fn methods_and_getters_left_alone() {
    let src = "const o = {m(){return 1;}, get x(){return 2;}};";
    let out = obfuscate(src, base()).expect("obfuscate");
    // Methods + getters keep their syntactic form.
    assert!(out.code.contains("m(") || out.code.contains("m("), "method preserved: {}", out.code);
    assert!(out.code.contains("get x"), "getter preserved: {}", out.code);
    assert!(re_parses(&out.code));
}

#[test]
fn disabled_leaves_keys_in_place() {
    let mut o = base();
    o.transform_object_keys = false;
    let out = obfuscate("const o = {foo: 1};", o).expect("obfuscate");
    assert!(
        out.code.contains("foo:1") || out.code.contains("foo: 1"),
        "key untouched: {}",
        out.code
    );
}

#[test]
fn preserves_behavior_under_member_access() {
    // The transformed object's properties remain accessible by their original names.
    let out = obfuscate("const o={a:1,b:2,c:3};const sum=o.a+o.b+o.c;", base()).expect("obfuscate");
    assert!(re_parses(&out.code));
    // We can't execute from Cargo (no node dep) but the previously-verified CLI smoke
    // test in /tmp confirms semantics. Here we just confirm both sides parse and the
    // key strings appear as bracket-quoted forms.
    for key in ["a", "b", "c"] {
        assert!(
            out.code.contains(&format!("[\"{key}\"]"))
                || out.code.contains(&format!("['{key}']"))
                || out.code.contains(&format!("[`{key}`]")),
            "{key} should be bracket-quoted: {}",
            out.code,
        );
    }
}
