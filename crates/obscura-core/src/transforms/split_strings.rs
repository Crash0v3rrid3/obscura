//! Split-strings transform — port of upstream's `SplitStringTransformer`.
//!
//! Upstream source: `node-transformers/converting-transformers/SplitStringTransformer.ts`
//!
//! Each `StringLiteral` whose character count exceeds `splitStringsChunkLength` is
//! rewritten into a left-associative `BinaryExpression` chain of `+` operators with
//! string-literal operands no longer than the chunk length.
//!
//! Options consumed: `splitStrings`, `splitStringsChunkLength`.
//!
//! Upstream operates on UTF-16 code units; we follow suit by splitting on `char_indices`
//! at UTF-16 boundaries via `encode_utf16` lengths to match.

use oxc_allocator::Allocator;
use oxc_ast::ast::{Expression, Program};
use oxc_ast::AstBuilder;
use oxc_ast_visit::walk_mut::walk_expression;
use oxc_ast_visit::VisitMut;
use oxc_span::SPAN;
use oxc_syntax::operator::BinaryOperator;

use crate::context::ObfuscationContext;
use crate::error::Result;
use crate::transforms::TransformStage;

#[derive(Debug)]
pub struct SplitStringsTransform;

impl TransformStage for SplitStringsTransform {
    fn name(&self) -> &'static str {
        "split-strings"
    }

    fn apply<'a>(
        &self,
        allocator: &'a Allocator,
        program: &mut Program<'a>,
        ctx: &mut ObfuscationContext,
    ) -> Result<()> {
        if !ctx.options.split_strings {
            return Ok(());
        }
        let chunk = ctx.options.split_strings_chunk_length.max(1) as usize;
        let mut splitter = Splitter { builder: AstBuilder::new(allocator), chunk };
        splitter.visit_program(program);
        Ok(())
    }
}

struct Splitter<'a> {
    builder: AstBuilder<'a>,
    chunk: usize,
}

impl<'a> VisitMut<'a> for Splitter<'a> {
    fn visit_expression(&mut self, it: &mut Expression<'a>) {
        walk_expression(self, it);
        let Expression::StringLiteral(lit) = it else { return };
        let value = lit.value.as_str();
        // Split on UTF-16 code-unit boundaries to mirror upstream (which operates on
        // JavaScript strings, themselves UTF-16). For ASCII the result is identical
        // to a byte-wise chunking; for non-BMP characters this preserves surrogate pairs.
        let chunks = chunk_utf16_units(value, self.chunk);
        if chunks.len() <= 1 {
            return;
        }
        let mut iter = chunks.into_iter();
        let Some(first) = iter.next() else { return };
        let first_str = self.builder.str(&first);
        let mut acc: Expression<'a> = self.builder.expression_string_literal(SPAN, first_str, None);
        for piece in iter {
            let right_str = self.builder.str(&piece);
            let right = self.builder.expression_string_literal(SPAN, right_str, None);
            acc = self.builder.expression_binary(SPAN, acc, BinaryOperator::Addition, right);
        }
        *it = acc;
    }
}

/// Split `s` into chunks each no longer than `chunk` UTF-16 code units. Surrogate pairs
/// (chars with `len_utf16() == 2`) are never split across chunks.
fn chunk_utf16_units(s: &str, chunk: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut current_units: usize = 0;
    for ch in s.chars() {
        let u = ch.len_utf16();
        if current_units + u > chunk && !current.is_empty() {
            out.push(std::mem::take(&mut current));
            current_units = 0;
        }
        current.push(ch);
        current_units += u;
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_simple_ascii() {
        assert_eq!(chunk_utf16_units("hello, world", 3), vec!["hel", "lo,", " wo", "rld"]);
    }

    #[test]
    fn chunk_shorter_than_chunk_size_returns_one_piece() {
        assert_eq!(chunk_utf16_units("ab", 5), vec!["ab"]);
    }

    #[test]
    fn chunk_preserves_surrogate_pairs() {
        // "😀" = 1 char, 2 UTF-16 units. chunk=1 means it can't split inside the pair.
        let out = chunk_utf16_units("😀😀", 1);
        // Each emoji ends up alone: never split, even though it overflows chunk=1.
        assert_eq!(out, vec!["😀", "😀"]);
    }
}
