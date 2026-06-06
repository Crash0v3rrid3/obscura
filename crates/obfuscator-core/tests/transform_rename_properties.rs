#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::doc_markdown)]
//! Integration tests for property renaming (safe mode).

use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_span::SourceType;

use obfuscator_core::{obfuscate, ObfuscatorOptions};

fn base() -> ObfuscatorOptions {
    let mut o = ObfuscatorOptions::default();
    o.seed = 1;
    o.compact = true;
    o.simplify = false;
    o.string_array = false;
    o.rename_globals = false;
    o.rename_properties = true;
    o
}

fn re_parses(code: &str) -> bool {
    let allocator = Allocator::default();
    Parser::new(&allocator, code, SourceType::default()).parse().errors.is_empty()
}

#[test]
fn renames_owned_properties() {
    let out =
        obfuscate("const o={alpha:1,beta:2};const x=o.alpha+o.beta;", base()).expect("obfuscate");
    assert!(!out.code.contains("alpha"), "alpha should be renamed: {}", out.code);
    assert!(!out.code.contains("beta"), "beta should be renamed: {}", out.code);
    assert!(re_parses(&out.code));
}

#[test]
fn preserves_member_access_to_non_owned_names() {
    // `Math.PI` accesses an external property — Math has no literal in our source, so
    // PI is unowned and must not be renamed (safe-mode guarantee).
    let out = obfuscate("const x = Math.PI;", base()).expect("obfuscate");
    assert!(out.code.contains("PI"), "external property must survive: {}", out.code);
    assert!(re_parses(&out.code));
}

#[test]
fn well_known_names_protected() {
    // `length`, `toString`, etc., are excluded even when they appear as keys.
    let src = "const obj = {length: 5, toString() {return 'x';}}; console.log(obj.length);";
    let out = obfuscate(src, base()).expect("obfuscate");
    assert!(out.code.contains("length"), "length must not be renamed: {}", out.code);
    assert!(out.code.contains("toString"), "toString must not be renamed: {}", out.code);
    assert!(re_parses(&out.code));
}

#[test]
fn disabled_leaves_keys_untouched() {
    let mut o = base();
    o.rename_properties = false;
    let out = obfuscate("const o={alpha:1};const x=o.alpha;", o).expect("obfuscate");
    assert!(out.code.contains("alpha"), "key should survive when off: {}", out.code);
}

#[test]
fn reserved_names_skipped() {
    let mut o = base();
    o.reserved_names = vec!["protectedKey".into()];
    let src = "const o={protectedKey:1,otherKey:2}; o.protectedKey++; o.otherKey++;";
    let out = obfuscate(src, o).expect("obfuscate");
    assert!(out.code.contains("protectedKey"), "reserved name must survive: {}", out.code);
    assert!(!out.code.contains("otherKey"), "non-reserved must be renamed: {}", out.code);
    assert!(re_parses(&out.code));
}
