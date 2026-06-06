//! Control-flow flattening — port of upstream's `ControlFlowTransformer` (binary-expression
//! dispatch-table variant).
//!
//! Upstream source: `node-transformers/control-flow-transformers/`
//!
//! For each function body, with probability `controlFlowFlatteningThreshold`, replace
//! every `BinaryExpression` in that body with a call into a per-body dispatch table.
//! One table entry per UNIQUE operator (e.g. `+`, `-`, `<=`) keeps the rewrite cheap and
//! defeats naive constant-folding deobfuscation.
//!
//! Pattern emitted:
//!
//! ```javascript
//! function add(a, b) {
//!     var _0xT = {
//!         _0xK1: function (a, b) { return a + b; },
//!     };
//!     return _0xT._0xK1(a, b);
//! }
//! ```
//!
//! Skips nested function bodies (each gets its own table when it's its turn).
//!
//! Options consumed: `controlFlowFlattening`, `controlFlowFlatteningThreshold`.

use oxc_allocator::{Allocator, Vec as ArenaVec};
use oxc_ast::ast::{
    Argument, ArrowFunctionExpression, Expression, FormalParameterKind, FunctionBody, FunctionType,
    ObjectPropertyKind, Program, PropertyKind, Statement, VariableDeclarationKind,
    VariableDeclarator,
};
use oxc_ast::{AstBuilder, NONE};
use oxc_ast_visit::{walk_mut, VisitMut};
use oxc_span::SPAN;
use oxc_syntax::operator::BinaryOperator;
use rand::Rng;
use rustc_hash::FxHashMap;

use crate::context::ObfuscationContext;
use crate::error::Result;
use crate::transforms::TransformStage;

#[derive(Debug)]
pub struct ControlFlowFlatteningTransform;

impl TransformStage for ControlFlowFlatteningTransform {
    fn name(&self) -> &'static str {
        "control-flow-flattening"
    }

    fn apply<'a>(
        &self,
        allocator: &'a Allocator,
        program: &mut Program<'a>,
        ctx: &mut ObfuscationContext,
    ) -> Result<()> {
        if !ctx.options.control_flow_flattening {
            return Ok(());
        }
        let mut v =
            Outer { allocator, threshold: ctx.options.control_flow_flattening_threshold, ctx };
        v.visit_program(program);
        Ok(())
    }
}

struct Outer<'a, 'c> {
    allocator: &'a Allocator,
    threshold: f32,
    ctx: &'c mut ObfuscationContext,
}

impl<'a> VisitMut<'a> for Outer<'a, '_> {
    fn visit_arrow_function_expression(&mut self, it: &mut ArrowFunctionExpression<'a>) {
        // Arrow functions with concise expression bodies (`() => expr`) can't safely
        // host an injected dispatch-table declaration without rewriting the implicit
        // return. Skip them entirely; the parent function body will pick up any
        // surrounding ops. Block-form arrow bodies (`() => { ... }`) flow through the
        // normal visit_function_body path below.
        if it.expression {
            return;
        }
        walk_mut::walk_arrow_function_expression(self, it);
    }

    fn visit_function_body(&mut self, it: &mut FunctionBody<'a>) {
        // First descend so nested function bodies are processed independently.
        walk_mut::walk_function_body(self, it);

        let roll: f32 = self.ctx.rng.gen_range(0.0..1.0);
        if roll >= self.threshold {
            return;
        }

        // Pass A: collect every unique BinaryOperator used directly in this body. Don't
        // descend into nested function bodies — they get their own dispatch.
        let mut ops: FxHashMap<BinaryOperator, String> = FxHashMap::default();
        {
            let mut c = OpCollector { ops: &mut ops, ctx: self.ctx };
            for stmt in &mut it.statements {
                c.visit_statement(stmt);
            }
        }
        if ops.is_empty() {
            return;
        }

        // Pass B: build the dispatch table identifier name and inject the declaration as
        // the first statement in the body. Built directly via AstBuilder — the dispatch
        // table never references anything from user scope, so re-parsing a synthesized
        // source string (the previous approach) was pure overhead on the hot path.
        let table_n = self.ctx.rng.gen_range(0x10_0000u32..0xff_ffff);
        let table_name = format!("_0x{table_n:x}");
        let table_in_arena: &'a str = self.allocator.alloc_str(&table_name);
        let builder = AstBuilder::new(self.allocator);
        let decl_stmt = build_dispatch_statement(builder, self.allocator, table_in_arena, &ops);

        // Pass C: rewrite each BinaryExpression to `table.<key>(left, right)`.
        {
            let mut r = OpRewriter {
                allocator: self.allocator,
                builder,
                table: table_in_arena,
                keys: &ops,
            };
            for stmt in &mut it.statements {
                r.visit_statement(stmt);
            }
        }

        it.statements.insert(0, decl_stmt);
    }
}

struct OpCollector<'o, 'c> {
    ops: &'o mut FxHashMap<BinaryOperator, String>,
    ctx: &'c mut ObfuscationContext,
}

impl<'a> VisitMut<'a> for OpCollector<'_, '_> {
    fn visit_expression(&mut self, it: &mut Expression<'a>) {
        if let Expression::BinaryExpression(bin) = it {
            if supported(bin.operator) && !self.ops.contains_key(&bin.operator) {
                let k = self.ctx.rng.gen_range(0x10_0000u32..0xff_ffff);
                self.ops.insert(bin.operator, format!("_0x{k:x}"));
            }
        }
        walk_mut::walk_expression(self, it);
    }

    // Do NOT descend into nested function bodies / arrow bodies; each gets its own pass.
    fn visit_function_body(&mut self, _: &mut FunctionBody<'a>) {}
}

struct OpRewriter<'a, 'k> {
    allocator: &'a Allocator,
    builder: AstBuilder<'a>,
    table: &'a str,
    keys: &'k FxHashMap<BinaryOperator, String>,
}

impl<'a> VisitMut<'a> for OpRewriter<'a, '_> {
    fn visit_expression(&mut self, it: &mut Expression<'a>) {
        walk_mut::walk_expression(self, it);
        let Expression::BinaryExpression(bin) = it else { return };
        if !supported(bin.operator) {
            return;
        }
        let Some(key) = self.keys.get(&bin.operator) else { return };

        // Build: <table>.<key>(left, right)
        let table_ident = self.builder.ident(self.table);
        let table_obj = self.builder.expression_identifier(SPAN, table_ident);
        let key_ident = self.builder.ident(key);
        let property = self.builder.identifier_name(SPAN, key_ident);
        let member = self.builder.member_expression_static(SPAN, table_obj, property, false);
        let callee = Expression::from(member);

        // Move left/right out of the binary expression with placeholder swaps.
        let left = std::mem::replace(&mut bin.left, self.builder.expression_null_literal(SPAN));
        let right = std::mem::replace(&mut bin.right, self.builder.expression_null_literal(SPAN));

        let mut args: ArenaVec<'a, Argument<'a>> = ArenaVec::new_in(self.allocator);
        args.push(Argument::from(left));
        args.push(Argument::from(right));

        let call = self.builder.expression_call::<Option<
            oxc_allocator::Box<'a, oxc_ast::ast::TSTypeParameterInstantiation<'a>>,
        >>(SPAN, callee, None, args, false);
        *it = call;
    }

    fn visit_function_body(&mut self, _: &mut FunctionBody<'a>) {}
}

/// Operators we support flattening. Logical operators (`&&`, `||`) and `,` aren't here
/// because their short-circuit semantics differ from a plain function call.
fn supported(op: BinaryOperator) -> bool {
    matches!(
        op,
        BinaryOperator::Addition
            | BinaryOperator::Subtraction
            | BinaryOperator::Multiplication
            | BinaryOperator::Division
            | BinaryOperator::Remainder
            | BinaryOperator::Exponential
            | BinaryOperator::LessThan
            | BinaryOperator::LessEqualThan
            | BinaryOperator::GreaterThan
            | BinaryOperator::GreaterEqualThan
            | BinaryOperator::Equality
            | BinaryOperator::Inequality
            | BinaryOperator::StrictEquality
            | BinaryOperator::StrictInequality
            | BinaryOperator::BitwiseAnd
            | BinaryOperator::BitwiseOR
            | BinaryOperator::BitwiseXOR
            | BinaryOperator::ShiftLeft
            | BinaryOperator::ShiftRight
            | BinaryOperator::ShiftRightZeroFill
    )
}

/// Build the dispatch table as a `var <table_name> = { <key>: function(a,b){return a OP b;}, ... };`
/// statement directly via `AstBuilder`, avoiding the source-string + parse round-trip that
/// dominated CFF cost in the heavy preset.
fn build_dispatch_statement<'a>(
    b: AstBuilder<'a>,
    allocator: &'a Allocator,
    table_name: &'a str,
    ops: &FxHashMap<BinaryOperator, String>,
) -> Statement<'a> {
    // Stable iteration order: sort by operator's textual form, matching the previous
    // source-string emitter. Keeps output deterministic across HashMap iteration orders.
    let mut entries: Vec<(&BinaryOperator, &String)> = ops.iter().collect();
    entries.sort_by_key(|(op, _)| operator_text(**op));

    let mut properties: ArenaVec<'a, ObjectPropertyKind<'a>> = ArenaVec::new_in(allocator);
    for (op, key) in entries {
        let key_str_in_arena: &'a str = allocator.alloc_str(key);
        let property_key = b.property_key_static_identifier(SPAN, b.ident(key_str_in_arena));
        let func = build_op_fn(b, allocator, *op);
        let prop = b.object_property_kind_object_property(
            SPAN,
            PropertyKind::Init,
            property_key,
            func,
            false,
            false,
            false,
        );
        properties.push(prop);
    }
    let object = b.expression_object(SPAN, properties);

    let id = b.binding_pattern_binding_identifier(SPAN, b.ident(table_name));

    let declarator: VariableDeclarator<'a> =
        b.variable_declarator(SPAN, VariableDeclarationKind::Var, id, NONE, Some(object), false);
    let mut declarators: ArenaVec<'a, VariableDeclarator<'a>> = ArenaVec::new_in(allocator);
    declarators.push(declarator);

    let decl = b.declaration_variable(SPAN, VariableDeclarationKind::Var, declarators, false);
    Statement::from(decl)
}

/// Build `function(a, b) { return a OP b; }` as an Expression.
fn build_op_fn<'a>(
    b: AstBuilder<'a>,
    allocator: &'a Allocator,
    op: BinaryOperator,
) -> Expression<'a> {
    // Param patterns: a, b
    let make_param = |name: &str| {
        let pattern = b.binding_pattern_binding_identifier(SPAN, b.ident(name));
        b.formal_parameter(
            SPAN,
            ArenaVec::new_in(allocator),
            pattern,
            NONE,
            NONE,
            false,
            None,
            false,
            false,
        )
    };
    let mut items = ArenaVec::new_in(allocator);
    items.push(make_param("a"));
    items.push(make_param("b"));
    let params = b.formal_parameters(SPAN, FormalParameterKind::FormalParameter, items, NONE);

    // Body: return a OP b;
    let left = b.expression_identifier(SPAN, b.ident("a"));
    let right = b.expression_identifier(SPAN, b.ident("b"));
    let bin = b.expression_binary(SPAN, left, op, right);
    let ret = b.statement_return(SPAN, Some(bin));
    let mut stmts = ArenaVec::new_in(allocator);
    stmts.push(ret);
    let body = b.function_body(SPAN, ArenaVec::new_in(allocator), stmts);

    b.expression_function(
        SPAN,
        FunctionType::FunctionExpression,
        None,
        false,
        false,
        false,
        NONE,
        NONE,
        params,
        NONE,
        Some(body),
    )
}

#[allow(clippy::match_same_arms)]
fn operator_text(op: BinaryOperator) -> &'static str {
    match op {
        BinaryOperator::Addition => "+",
        BinaryOperator::Subtraction => "-",
        BinaryOperator::Multiplication => "*",
        BinaryOperator::Division => "/",
        BinaryOperator::Remainder => "%",
        BinaryOperator::Exponential => "**",
        BinaryOperator::LessThan => "<",
        BinaryOperator::LessEqualThan => "<=",
        BinaryOperator::GreaterThan => ">",
        BinaryOperator::GreaterEqualThan => ">=",
        BinaryOperator::Equality => "==",
        BinaryOperator::Inequality => "!=",
        BinaryOperator::StrictEquality => "===",
        BinaryOperator::StrictInequality => "!==",
        BinaryOperator::BitwiseAnd => "&",
        BinaryOperator::BitwiseOR => "|",
        BinaryOperator::BitwiseXOR => "^",
        BinaryOperator::ShiftLeft => "<<",
        BinaryOperator::ShiftRight => ">>",
        BinaryOperator::ShiftRightZeroFill => ">>>",
        _ => "+",
    }
}
