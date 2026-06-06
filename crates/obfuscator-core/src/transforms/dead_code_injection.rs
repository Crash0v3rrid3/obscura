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
//!   `if ('<a>' === '<b>') { <random no-op statement> }`
//! where `<a>` and `<b>` are distinct random hex strings — semantically `false` but
//! statically opaque without string-equality propagation.
//!
//! Options consumed: `deadCodeInjection`, `deadCodeInjectionThreshold`.

use oxc_allocator::Allocator;
use oxc_ast::ast::{BlockStatement, FunctionBody, Program};
use oxc_ast_visit::{walk_mut, VisitMut};
use oxc_parser::Parser;
use oxc_span::SourceType;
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
        let src = format!("if('{a:x}'==='{b:x}'){{var _0x{placeholder:x}=0x0;}}");
        let bumped: &'a str = self.allocator.alloc_str(&src);
        let parsed = Parser::new(self.allocator, bumped, SourceType::default()).parse();
        if !parsed.errors.is_empty() {
            return;
        }
        if let Some(stmt) = parsed.program.body.into_iter().next() {
            statements.insert(0, stmt);
        }
    }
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
