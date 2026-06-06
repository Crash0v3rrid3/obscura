#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::doc_markdown)]
//! Integration test for numbers-to-expressions.
//!
//! Verifies: (1) gated on option; (2) integer literals are rewritten into expressions;
//! (3) output re-parses; (4) evaluated expressions sum back to the originals.

use oxc_allocator::Allocator;
use oxc_ast::ast::{Expression, Statement};
use oxc_parser::Parser;
use oxc_span::SourceType;

use obfuscator_core::{obfuscate, ObfuscatorOptions};

fn opts(enable: bool) -> ObfuscatorOptions {
    let mut o = ObfuscatorOptions::default();
    o.seed = 1;
    o.compact = true;
    o.simplify = false;
    o.string_array = false;
    o.numbers_to_expressions = enable;
    o
}

#[test]
fn disabled_leaves_numbers_alone() {
    let out = obfuscate("const x = 12345;", opts(false)).expect("obfuscate");
    assert!(out.code.contains("12345"), "expected literal preserved; got: {}", out.code);
}

#[test]
fn enabled_rewrites_integer_literals() {
    let out = obfuscate("const x = 12345;", opts(true)).expect("obfuscate");
    // The literal should no longer appear verbatim — it was split into a sum.
    assert!(!out.code.contains("12345"), "expected literal split; got: {}", out.code);
    // Multiple numeric terms means at least one '+' or '-' joining them.
    let arith = out.code.chars().filter(|c| *c == '+' || *c == '-').count();
    assert!(arith >= 1, "expected at least one '+' or '-' term separator; got: {}", out.code);
}

#[test]
fn floats_with_fractional_part_are_untouched() {
    let out = obfuscate("const x = 3.14;", opts(true)).expect("obfuscate");
    assert!(out.code.contains("3.14"), "fractional float should be intact; got: {}", out.code);
}

#[test]
fn bigint_literals_untouched() {
    let out = obfuscate("const x = 9007199254740993n;", opts(true)).expect("obfuscate");
    assert!(out.code.contains("9007199254740993n"), "bigint should be intact; got: {}", out.code);
}

#[test]
fn output_re_parses() {
    let out = obfuscate("const a = 42; const b = -17; const c = 1000000;", opts(true))
        .expect("obfuscate");
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, &out.code, SourceType::default()).parse();
    assert!(parsed.errors.is_empty(), "re-parse failed: {:?}", parsed.errors);
}

#[test]
fn evaluated_expression_equals_original_for_many_values() {
    let originals: &[i64] =
        &[2, 17, 42, -17, 100, -100, 12345, -12345, 1_000_000, i64::from(i32::MAX)];
    use std::fmt::Write;
    let mut src = String::new();
    for (i, v) in originals.iter().enumerate() {
        writeln!(&mut src, "const v{i} = {v};").unwrap();
    }
    let out = obfuscate(&src, opts(true)).expect("obfuscate");

    // Re-parse and evaluate each `const vN = <expr>` initializer.
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, &out.code, SourceType::default()).parse();
    assert!(parsed.errors.is_empty(), "re-parse failed: {:?}", parsed.errors);
    let program = parsed.program;

    let mut seen = Vec::new();
    for stmt in &program.body {
        let Statement::VariableDeclaration(decl) = stmt else { continue };
        for d in &decl.declarations {
            let init = d.init.as_ref().expect("init present");
            seen.push(eval_int(init));
        }
    }
    let expected: Vec<i64> = originals.to_vec();
    assert_eq!(seen, expected, "evaluated values differ from originals");
}

/// Tiny constant evaluator: integer NumericLiterals, UnaryExpression(-/+), BinaryExpression(+/-/*).
fn eval_int(expr: &Expression<'_>) -> i64 {
    match expr {
        Expression::NumericLiteral(lit) => lit.value as i64,
        Expression::UnaryExpression(u) => {
            use oxc_syntax::operator::UnaryOperator;
            let v = eval_int(&u.argument);
            match u.operator {
                UnaryOperator::UnaryNegation => -v,
                UnaryOperator::UnaryPlus => v,
                _ => panic!("unexpected unary operator: {:?}", u.operator),
            }
        }
        Expression::BinaryExpression(b) => {
            use oxc_syntax::operator::BinaryOperator;
            let l = eval_int(&b.left);
            let r = eval_int(&b.right);
            match b.operator {
                BinaryOperator::Addition => l + r,
                BinaryOperator::Subtraction => l - r,
                BinaryOperator::Multiplication => l * r,
                _ => panic!("unexpected binary operator: {:?}", b.operator),
            }
        }
        Expression::ParenthesizedExpression(p) => eval_int(&p.expression),
        other => panic!("unsupported expression in evaluator: {other:?}"),
    }
}

// NOTE: We construct numeric literals with NumberBase::Hex so the AST records hex base,
// but oxc's compact codegen elects whichever literal form produces the shortest output.
// For small integers decimal is often shorter than hex, so we DON'T assert on the
// emitted base — see the comment on signed_literal in the transform module.
