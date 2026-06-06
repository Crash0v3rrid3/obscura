#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::doc_markdown)]
//! Integration tests for unicode-escape-sequence.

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
    o.unicode_escape_sequence = true;
    o
}

fn re_parses(code: &str) -> bool {
    let allocator = Allocator::default();
    Parser::new(&allocator, code, SourceType::default()).parse().errors.is_empty()
}

#[test]
fn escapes_ascii_strings() {
    let out = obfuscate("const x='hello';", base()).expect("obfuscate");
    assert!(!out.code.contains("'hello'"), "raw string should be escaped: {}", out.code);
    assert!(out.code.contains(r"\x68"), "expected \\x68 escape for 'h': {}", out.code);
    assert!(re_parses(&out.code));
}

#[test]
fn disabled_leaves_strings_in_clear() {
    let mut o = base();
    o.unicode_escape_sequence = false;
    let out = obfuscate("const x='hello';", o).expect("obfuscate");
    // Either the literal survives or is template-quoted but readable.
    assert!(out.code.contains("hello"), "off-mode should keep readable string: {}", out.code);
}

#[test]
fn template_interpolation_left_alone() {
    let out = obfuscate("const name='X'; const x=`hi ${name}`;", base()).expect("obfuscate");
    // Interpolating template not transformed; identifier survives.
    assert!(out.code.contains("${"), "interpolation must be preserved: {}", out.code);
    assert!(re_parses(&out.code));
}

#[test]
fn unicode_chars_emit_u_escapes() {
    let out = obfuscate("const x='\\u4f60';", base()).expect("obfuscate");
    // Output must contain the 你 escape (either re-emitted by us or preserved from
    // oxc codegen) and must NOT contain the raw CJK character.
    assert!(out.code.contains("\\u4f60"), "expected \\u4f60 escape: {}", out.code);
    assert!(!out.code.contains('你'), "raw CJK char should not appear: {}", out.code);
    assert!(re_parses(&out.code));
}
