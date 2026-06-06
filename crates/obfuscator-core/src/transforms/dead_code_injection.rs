//! Dead-code-injection transform — port of upstream's `DeadCodeInjectionTransformer`.
//!
//! Upstream source: `node-transformers/dead-code-injection-transformers/`
//!
//! Inserts statically-unreachable code blocks (gated by opaque-false predicates) at
//! random positions in each function body. The blocks never execute but defeat naive
//! static analysis: a deobfuscator can't always prove the predicate is constant without
//! constant-propagation.
//!
//! v1 ships a basic pattern: for each `BlockStatement` body with at least two statements,
//! with probability `deadCodeInjectionThreshold`, prepend
//!   `if ('<a>' === '<b>') { var _0xN = 0; }`
//! where `<a>` and `<b>` are distinct random hex strings — semantically `false` but
//! statically opaque without string-equality propagation.
//!
//! Options consumed: `deadCodeInjection`, `deadCodeInjectionThreshold`.

use oxc_allocator::{Allocator, Vec as ArenaVec};
use oxc_ast::ast::{
    BlockStatement, FunctionBody, NumberBase, Program, Statement, VariableDeclarationKind,
    VariableDeclarator,
};
use oxc_ast::{AstBuilder, NONE};
use oxc_ast_visit::{walk_mut, VisitMut};
use oxc_span::SPAN;
use oxc_syntax::operator::BinaryOperator;
use rand::Rng;

use crate::context::ObfuscationContext;
use crate::error::Result;
use crate::transforms::TransformStage;

#[derive(Debug)]
pub struct DeadCodeInjectionTransform;

impl TransformStage for DeadCodeInjectionTransform {
    fn name(&self) -> &'static str {
        "dead-code-injection"
    }

    fn apply<'a>(
        &self,
        allocator: &'a Allocator,
        program: &mut Program<'a>,
        ctx: &mut ObfuscationContext,
    ) -> Result<()> {
        if !ctx.options.dead_code_injection {
            return Ok(());
        }
        let mut injector =
            Injector { allocator, threshold: ctx.options.dead_code_injection_threshold, ctx };
        injector.visit_program(program);
        Ok(())
    }
}

struct Injector<'a, 'c> {
    allocator: &'a Allocator,
    threshold: f32,
    ctx: &'c mut ObfuscationContext,
}

impl<'a> Injector<'a, '_> {
    fn maybe_inject(
        &mut self,
        statements: &mut oxc_allocator::Vec<'a, oxc_ast::ast::Statement<'a>>,
    ) {
        if statements.len() < 2 {
            return;
        }
        let roll: f32 = self.ctx.rng.gen_range(0.0..1.0);
        if roll >= self.threshold {
            return;
        }
        let a = self.ctx.rng.gen_range(0x10_0000u64..0xff_ffff);
        let b = loop {
            let v = self.ctx.rng.gen_range(0x10_0000u64..0xff_ffff);
            if v != a {
                break v;
            }
        };
        let placeholder = self.ctx.rng.gen_range(0x10_0000u64..0xff_ffff);

        // Build `if ('a' === 'b') { var _0x<placeholder> = 0x0; }` directly via AstBuilder.
        // Avoids re-entering the parser on every dead-code injection site (was the dominant
        // cost in the heavy preset for this transform).
        let stmt = build_dead_if(self.allocator, a, b, placeholder);
        statements.insert(0, stmt);
    }
}

fn build_dead_if<'a>(allocator: &'a Allocator, a: u64, b: u64, placeholder: u64) -> Statement<'a> {
    let builder = AstBuilder::new(allocator);

    // Test: 'a' === 'b'
    let a_hex = format!("{a:x}");
    let b_hex = format!("{b:x}");
    let a_str = builder.str(&a_hex);
    let b_str = builder.str(&b_hex);
    let lit_a = builder.expression_string_literal(SPAN, a_str, None);
    let lit_b = builder.expression_string_literal(SPAN, b_str, None);
    let test = builder.expression_binary(SPAN, lit_a, BinaryOperator::StrictEquality, lit_b);

    // Consequent body: var _0x<placeholder> = 0x0;
    let var_name = format!("_0x{placeholder:x}");
    let bp = builder.binding_pattern_binding_identifier(SPAN, builder.ident(&var_name));
    let init_raw = builder.str("0x0");
    let init = builder.expression_numeric_literal(SPAN, 0.0, Some(init_raw), NumberBase::Hex);
    let declarator: VariableDeclarator<'a> = builder.variable_declarator(
        SPAN,
        VariableDeclarationKind::Var,
        bp,
        NONE,
        Some(init),
        false,
    );
    let mut declarators: ArenaVec<'a, VariableDeclarator<'a>> = ArenaVec::new_in(allocator);
    declarators.push(declarator);
    let var_decl =
        builder.declaration_variable(SPAN, VariableDeclarationKind::Var, declarators, false);
    let var_stmt = Statement::from(var_decl);

    let mut body: ArenaVec<'a, Statement<'a>> = ArenaVec::new_in(allocator);
    body.push(var_stmt);
    let block = builder.block_statement(SPAN, body);
    let consequent = Statement::BlockStatement(oxc_allocator::Box::new_in(block, allocator));

    builder.statement_if(SPAN, test, consequent, None)
}

impl<'a> VisitMut<'a> for Injector<'a, '_> {
    fn visit_block_statement(&mut self, it: &mut BlockStatement<'a>) {
        walk_mut::walk_block_statement(self, it);
        self.maybe_inject(&mut it.body);
    }

    fn visit_function_body(&mut self, it: &mut FunctionBody<'a>) {
        walk_mut::walk_function_body(self, it);
        self.maybe_inject(&mut it.statements);
    }
}
