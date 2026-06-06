#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::doc_markdown)]
//! Integration test for the split-strings transform.
//!
//! Verifies: (1) the transform fires only when enabled; (2) string literals
//! longer than `chunk` are rewritten into `+` chains of shorter literals;
//! (3) re-parsing the output succeeds; (4) the concatenation evaluates to
//! the original string.

use oxc_allocator::Allocator;
use oxc_ast::ast::Expression;
use oxc_parser::Parser;
use oxc_span::SourceType;

use obfuscator_core::{obfuscate, ObfuscatorOptions};

fn opts(chunk: u32) -> ObfuscatorOptions {
    let mut o = ObfuscatorOptions::default();
    o.seed = 1;
    o.compact = true;
    o.simplify = false;
    o.string_array = false;
    o.split_strings = true;
    o.split_strings_chunk_length = chunk;
    o
}

#[test]
fn disabled_by_default_for_missing_option() {
    let mut o = ObfuscatorOptions::default();
    o.split_strings = false;
    o.string_array = false;
    o.simplify = false;
    let out = obfuscate("const s = 'hello world';", o).expect("obfuscate");
    // No `+` introduced.
    assert!(!out.code.contains('+'), "should not split when disabled, got: {}", out.code);
}

#[test]
fn splits_long_literal_at_chunk_boundary() {
    let out = obfuscate("const s = 'hello, world';", opts(3)).expect("obfuscate");
    // We expect 4 chunks: 'hel'+'lo,'+' wo'+'rld' (using whatever quote oxc picks).
    let plus_count = out.code.chars().filter(|c| *c == '+').count();
    assert_eq!(plus_count, 3, "expected 3 '+' for 4 chunks, got: {}", out.code);
}

#[test]
fn short_literals_left_alone() {
    let out = obfuscate("const s = 'hi';", opts(3)).expect("obfuscate");
    assert!(!out.code.contains('+'), "short string should be untouched: {}", out.code);
}

#[test]
fn output_re_parses_cleanly() {
    let out = obfuscate("const s = 'hello, world';", opts(3)).expect("obfuscate");
    let allocator = Allocator::default();
    let parse_result = Parser::new(&allocator, &out.code, SourceType::default()).parse();
    assert!(parse_result.errors.is_empty(), "re-parse errors: {:?}", parse_result.errors);
}

#[test]
fn concatenation_reconstructs_original_value() {
    let original = "hello, world";
    let src = format!("const s = '{original}';");
    let out = obfuscate(&src, opts(3)).expect("obfuscate");
    // Re-parse and walk the BinaryExpression chain on the RHS, collecting literal pieces.
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, &out.code, SourceType::default()).parse();
    let program = parsed.program;
    let stmt = &program.body[0];
    let oxc_ast::ast::Statement::VariableDeclaration(decl) = stmt else {
        panic!("expected var decl")
    };
    let init = decl.declarations[0].init.as_ref().expect("init");
    let mut pieces: Vec<String> = Vec::new();
    collect_string_pieces(init, &mut pieces);
    let reconstructed: String = pieces.concat();
    assert_eq!(reconstructed, original);
}

fn collect_string_pieces(expr: &Expression<'_>, out: &mut Vec<String>) {
    match expr {
        Expression::StringLiteral(lit) => out.push(lit.value.as_str().to_string()),
        Expression::BinaryExpression(bin) => {
            collect_string_pieces(&bin.left, out);
            collect_string_pieces(&bin.right, out);
        }
        Expression::TemplateLiteral(tpl) if tpl.expressions.is_empty() => {
            // oxc minify may pick template literals for short ASCII strings.
            if let Some(q) = tpl.quasis.first() {
                out.push(
                    q.value.cooked.as_ref().map_or_else(
                        || q.value.raw.as_str().to_string(),
                        |c| c.as_str().to_string(),
                    ),
                );
            }
        }
        other => panic!("unexpected expression in concat chain: {other:?}"),
    }
}

#[test]
fn handles_unicode_without_splitting_surrogates() {
    // 4 emojis * 2 UTF-16 units = 8 units. chunk=3 means we get pieces of 1 emoji each
    // (can't pack 2 into 3 units, can't split inside one).
    let out = obfuscate("const s = '😀😀😀😀';", opts(3)).expect("obfuscate");
    // Re-parse must succeed (no broken surrogate pairs).
    let allocator = Allocator::default();
    let parse_result = Parser::new(&allocator, &out.code, SourceType::default()).parse();
    assert!(
        parse_result.errors.is_empty(),
        "surrogate split produced parse errors: {:?}",
        parse_result.errors
    );
}
