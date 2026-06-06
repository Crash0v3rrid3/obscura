#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::doc_markdown)]
//! stringArrayCallsTransform + stringArrayWrappersCount integration tests.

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
    o.string_array_index_shift = false;
    o.string_array_calls_transform = false;
    o.string_array_wrappers_count = 0;
    o
}

fn re_parses(code: &str) -> bool {
    let allocator = Allocator::default();
    Parser::new(&allocator, code, SourceType::default()).parse().errors.is_empty()
}

#[test]
fn no_calls_transform_no_aliases() {
    let out = obfuscate("const x='a';const y='b';", base()).expect("obfuscate");
    // Wrapper is used directly; no `const _0x...= _0x...;` alias pattern.
    assert!(
        !out.code.contains("=_0x") || out.code.matches('=').count() <= 4,
        "no aliases: {}",
        out.code
    );
}

#[test]
fn calls_transform_with_one_wrapper_emits_one_alias() {
    let mut o = base();
    o.string_array_calls_transform = true;
    o.string_array_wrappers_count = 1;
    let out = obfuscate("const a='one';const b='two';", o).expect("obfuscate");
    // Look for at least one `const _0x... = _0x...;` alias declaration.
    assert!(out.code.contains("const _0x"), "expected at least one const alias: {}", out.code);
    assert!(re_parses(&out.code));
}

#[test]
fn calls_transform_with_chain_emits_n_aliases() {
    let mut o = base();
    o.string_array_calls_transform = true;
    o.string_array_wrappers_count = 3;
    let out = obfuscate("const a='one';const b='two';", o).expect("obfuscate");
    // Count `const _0x` occurrences that look like aliases (not function or var).
    let aliases = out.code.matches("const _0x").count();
    // 3 aliases + 2 user consts.
    assert!(aliases >= 3, "expected >=3 const aliases; got {aliases}: {}", out.code);
    assert!(re_parses(&out.code));
}
