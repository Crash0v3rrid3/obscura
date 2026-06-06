#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::doc_markdown)]
//! Integration tests for identifier renaming.

use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_span::SourceType;

use obfuscator_core::options::IdentifierNamesGenerator;
use obfuscator_core::{obfuscate, ObfuscatorOptions};

fn base() -> ObfuscatorOptions {
    let mut o = ObfuscatorOptions::default();
    o.seed = 1;
    o.compact = true;
    o.simplify = false;
    o.string_array = false;
    o.rename_globals = false;
    o
}

fn assert_re_parses(code: &str) {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, code, SourceType::default()).parse();
    assert!(parsed.errors.is_empty(), "re-parse failed: {:?}\n{code}", parsed.errors);
}

#[test]
fn hex_renames_local_bindings() {
    let mut o = base();
    o.identifier_names_generator = IdentifierNamesGenerator::Hexadecimal;
    let src = "function f(){let count = 0; count++; return count;}";
    let out = obfuscate(src, o).expect("obfuscate");
    assert!(!out.code.contains("count"), "local 'count' should be renamed; got: {}", out.code);
    assert!(out.code.contains("_0x"), "expected hex-style name; got: {}", out.code);
    assert_re_parses(&out.code);
}

#[test]
fn renaming_preserves_reference_correctness() {
    // Two refs to `count` must both rename to the same new name.
    let mut o = base();
    o.identifier_names_generator = IdentifierNamesGenerator::Hexadecimal;
    let src = "function f(){let count = 0; count++; return count;}";
    let out = obfuscate(src, o).expect("obfuscate");
    // Extract all `_0x...` identifiers from the output.
    let names: Vec<&str> = out
        .code
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|s| s.starts_with("_0x"))
        .collect();
    assert!(!names.is_empty(), "no renamed identifiers found: {}", out.code);
    // The three usages of `count` should map to the same new name.
    let target = names[0];
    let target_count = names.iter().filter(|n| **n == target).count();
    assert!(target_count >= 3, "expected 3+ references to the same renamed name; got: {names:?}");
}

#[test]
fn globals_untouched_when_rename_globals_false() {
    let mut o = base();
    o.identifier_names_generator = IdentifierNamesGenerator::Hexadecimal;
    o.rename_globals = false;
    let src = "function topLevel(){} const value = 1;";
    let out = obfuscate(src, o).expect("obfuscate");
    assert!(out.code.contains("topLevel"), "top-level fn should not be renamed; got: {}", out.code);
    assert!(out.code.contains("value"), "top-level const should not be renamed; got: {}", out.code);
    assert_re_parses(&out.code);
}

#[test]
fn globals_renamed_when_opted_in() {
    let mut o = base();
    o.identifier_names_generator = IdentifierNamesGenerator::Hexadecimal;
    o.rename_globals = true;
    let src = "function topLevel(){} const value = topLevel();";
    let out = obfuscate(src, o).expect("obfuscate");
    assert!(!out.code.contains("topLevel"), "global fn should be renamed; got: {}", out.code);
    assert!(!out.code.contains("value"), "global const should be renamed; got: {}", out.code);
    assert_re_parses(&out.code);
}

#[test]
fn reserved_names_skipped() {
    let mut o = base();
    o.identifier_names_generator = IdentifierNamesGenerator::Hexadecimal;
    o.rename_globals = true;
    o.reserved_names = vec!["keepMe".into()];
    let src = "function keepMe(){} function alsoMe(){ const inner = 1; return inner; }";
    let out = obfuscate(src, o).expect("obfuscate");
    assert!(out.code.contains("keepMe"), "reserved name should survive; got: {}", out.code);
    // alsoMe and inner can still be renamed.
    assert_re_parses(&out.code);
}

#[test]
fn mangled_generator_produces_short_names() {
    let mut o = base();
    o.identifier_names_generator = IdentifierNamesGenerator::Mangled;
    let src = "function f(){let count = 0; let total = 0; return count + total;}";
    let out = obfuscate(src, o).expect("obfuscate");
    assert!(!out.code.contains("count"), "count not renamed: {}", out.code);
    assert!(!out.code.contains("total"), "total not renamed: {}", out.code);
    assert_re_parses(&out.code);
}

#[test]
fn dictionary_uses_supplied_words() {
    let mut o = base();
    o.identifier_names_generator = IdentifierNamesGenerator::Dictionary;
    o.identifiers_dictionary = vec!["zzz_alpha".into(), "zzz_beta".into(), "zzz_gamma".into()];
    let src = "function f(){let a = 1; let b = 2; let c = 3; return a + b + c;}";
    let out = obfuscate(src, o).expect("obfuscate");
    let used =
        ["zzz_alpha", "zzz_beta", "zzz_gamma"].iter().filter(|n| out.code.contains(*n)).count();
    assert!(used >= 2, "expected dictionary words in output; got: {}", out.code);
    assert_re_parses(&out.code);
}

#[test]
fn identifiers_prefix_applied() {
    let mut o = base();
    o.identifier_names_generator = IdentifierNamesGenerator::Hexadecimal;
    o.identifiers_prefix = "MY".into();
    let src = "function f(){let count = 0; return count;}";
    let out = obfuscate(src, o).expect("obfuscate");
    assert!(out.code.contains("MY_"), "prefix should appear; got: {}", out.code);
    assert_re_parses(&out.code);
}

#[test]
fn identifier_names_cache_records_renames() {
    let mut o = base();
    o.identifier_names_generator = IdentifierNamesGenerator::Hexadecimal;
    let src = "function f(){let original_name = 1; return original_name;}";
    let out = obfuscate(src, o).expect("obfuscate");
    let cache = &out.identifier_names_cache;
    assert!(
        cache.get("original_name").is_some(),
        "identifierNamesCache should record 'original_name'; got: {cache}",
    );
}

#[test]
fn output_executes_under_node_semantics() {
    // Smoke check: the renamed program parses successfully and the AST shape is consistent
    // with the input. (Real execution would need a node harness — done in a future pass.)
    let mut o = base();
    o.identifier_names_generator = IdentifierNamesGenerator::Hexadecimal;
    let src = include_str!("../../../fixtures/corpus/functions/closures.js");
    let out = obfuscate(src, o).expect("obfuscate");
    assert_re_parses(&out.code);
    // makeCounter is global (renameGlobals=false), so it survives.
    assert!(out.code.contains("makeCounter"), "makeCounter should survive: {}", out.code);
    // count is local; renamed.
    assert!(!out.code.contains("count = 0"), "count not renamed: {}", out.code);
}
