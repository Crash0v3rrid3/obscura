//! Numbers-to-expressions transform — port of upstream's `NumberToNumericalExpressionTransformer`.
//!
//! Upstream source: `node-transformers/converting-transformers/NumberToNumericalExpressionTransformer.ts`
//!
//! Replaces each integer `NumericLiteral` with a `BinaryExpression` of 2–4 hex-formatted
//! terms that sum to the original. Floats with fractional parts and `BigInt` literals are
//! left intact (upstream's behavior).
//!
//! Options consumed: `numbersToExpressions`.
//!
//! We use the obfuscator's seeded RNG (`ctx.rng`) so output is deterministic. Byte-exact
//! parity with upstream is NOT a goal — the partition is random and upstream's RNG draws
//! differ from ours. Semantic equivalence (the partition sums to the original) is checked
//! in the integration tests.

use oxc_allocator::Allocator;
use oxc_ast::ast::{Expression, NumberBase, Program};
use oxc_ast::AstBuilder;
use oxc_ast_visit::walk_mut::walk_expression;
use oxc_ast_visit::VisitMut;
use oxc_span::SPAN;
use oxc_syntax::operator::BinaryOperator;
use rand::Rng;
use rand_chacha::ChaCha20Rng;

use crate::context::ObfuscationContext;
use crate::error::Result;
use crate::transforms::TransformStage;

#[derive(Debug)]
pub struct NumbersToExpressionsTransform;

impl TransformStage for NumbersToExpressionsTransform {
    fn name(&self) -> &'static str {
        "numbers-to-expressions"
    }

    fn apply<'a>(
        &self,
        allocator: &'a Allocator,
        program: &mut Program<'a>,
        ctx: &mut ObfuscationContext,
    ) -> Result<()> {
        if !ctx.options.numbers_to_expressions {
            return Ok(());
        }
        let mut v = Splitter { builder: AstBuilder::new(allocator), rng: &mut ctx.rng };
        v.visit_program(program);
        Ok(())
    }
}

struct Splitter<'a, 'r> {
    builder: AstBuilder<'a>,
    rng: &'r mut ChaCha20Rng,
}

impl<'a> VisitMut<'a> for Splitter<'a, '_> {
    fn visit_expression(&mut self, it: &mut Expression<'a>) {
        walk_expression(self, it);
        let Expression::NumericLiteral(lit) = it else { return };
        let v = lit.value;
        // Skip non-finite, non-integers (with fractional parts), and very small magnitudes.
        if !v.is_finite() || v.fract() != 0.0 {
            return;
        }
        // Limit to magnitudes representable as i64 — safe addition range.
        if !(-(i64::MAX as f64)..=(i64::MAX as f64)).contains(&v) {
            return;
        }
        let n = v as i64;
        if n.abs() < 2 {
            // Nothing meaningful to split.
            return;
        }
        let terms = partition(n, self.rng);
        debug_assert_eq!(terms.iter().sum::<i64>(), n);
        *it = build_sum(&self.builder, &terms);
    }
}

/// Partition `n` into 2–4 integer terms (possibly negative) that sum to `n`. Terms avoid 0.
///
/// Algorithm: pick `k-1` random terms in `[-|n|, |n|]` (rerolling zero), let the last term
/// be the remainder. If the remainder is 0, nudge it to ±1 and compensate by adjusting an
/// earlier term (also keeping it non-zero).
fn partition(n: i64, rng: &mut ChaCha20Rng) -> Vec<i64> {
    let k = rng.gen_range(2..=4);
    let bound = n.abs().max(1);
    let mut terms: Vec<i64> = Vec::with_capacity(k);
    let mut remaining = n;
    for _ in 0..k - 1 {
        // Reroll until non-zero. The bound is ≥1 so this terminates quickly.
        let mut t;
        loop {
            t = rng.gen_range(-bound..=bound);
            if t != 0 {
                break;
            }
        }
        terms.push(t);
        remaining -= t;
    }
    if remaining == 0 {
        // Nudge last accumulated term by 1 (preserving non-zero) and absorb the delta.
        if let Some(last) = terms.last_mut() {
            // Move it away from 0 to keep it non-zero.
            if *last > 0 {
                *last += 1;
                remaining = -1;
            } else {
                *last -= 1;
                remaining = 1;
            }
        } else {
            remaining = 1;
        }
    }
    terms.push(remaining);
    terms
}

fn build_sum<'a>(b: &AstBuilder<'a>, terms: &[i64]) -> Expression<'a> {
    let mut iter = terms.iter().copied();
    let first = iter.next().unwrap_or(0);
    let mut acc = signed_literal(b, first);
    for t in iter {
        let right = signed_literal(b, t);
        acc = b.expression_binary(SPAN, acc, BinaryOperator::Addition, right);
    }
    acc
}

/// Build a literal expression for `n`. Negative values become `UnaryExpression(-)` around
/// a positive hex literal — matches upstream's emit style and avoids signed numeric-literal
/// representation issues.
fn signed_literal<'a>(b: &AstBuilder<'a>, n: i64) -> Expression<'a> {
    if n < 0 {
        let pos = u64_to_hex_literal(b, n.unsigned_abs());
        b.expression_unary(SPAN, oxc_syntax::operator::UnaryOperator::UnaryNegation, pos)
    } else {
        u64_to_hex_literal(b, n as u64)
    }
}

fn u64_to_hex_literal<'a>(b: &AstBuilder<'a>, n: u64) -> Expression<'a> {
    let raw_str = format!("0x{n:x}");
    let raw = b.str(&raw_str);
    b.expression_numeric_literal(SPAN, n as f64, Some(raw), NumberBase::Hex)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand_chacha::rand_core::SeedableRng;

    #[test]
    fn partition_sums_to_input_for_various_seeds() {
        for seed in 0..20u64 {
            for n in [-1_000_000_i64, -1234, -2, 2, 1234, 1_000_000] {
                let mut rng = ChaCha20Rng::seed_from_u64(seed);
                let terms = partition(n, &mut rng);
                assert!(terms.len() >= 2 && terms.len() <= 4, "k out of range: {terms:?}");
                assert!(terms.iter().all(|t| *t != 0), "zero term: {terms:?}");
                let sum: i64 = terms.iter().sum();
                assert_eq!(sum, n, "n={n} seed={seed} terms={terms:?}");
            }
        }
    }
}
