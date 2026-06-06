//! Transform-object-keys — port of upstream's `ObjectExpressionKeysTransformer`.
//!
//! Upstream source: `node-transformers/converting-transformers/ObjectExpressionKeysTransformer.ts`
//!
//! Upstream rewrites top-level `const X = {a: 1, b: 2}` into a multi-statement form
//! that assigns each property via bracket access. That requires statement-list mutation
//! tied to the surrounding scope. Our v1 ships a simpler transformation that achieves
//! roughly the same anti-static-analysis effect without statement-list surgery:
//! every non-computed, non-method, non-accessor `ObjectProperty.key` is rewritten to a
//! computed `StringLiteral` (`{a: 1}` → `{['a']: 1}`). The behavior is identical; the
//! key strings then become eligible for the string-array transform.
//!
//! Options consumed: `transformObjectKeys`.

use oxc_allocator::Allocator;
use oxc_ast::ast::{ObjectPropertyKind, Program, PropertyKey, PropertyKind};
use oxc_ast::AstBuilder;
use oxc_ast_visit::{walk_mut, VisitMut};
use oxc_span::SPAN;

use crate::context::ObfuscationContext;
use crate::error::Result;
use crate::transforms::TransformStage;

#[derive(Debug)]
pub struct TransformObjectKeysTransform;

impl TransformStage for TransformObjectKeysTransform {
    fn name(&self) -> &'static str {
        "transform-object-keys"
    }

    fn apply<'a>(
        &self,
        allocator: &'a Allocator,
        program: &mut Program<'a>,
        ctx: &mut ObfuscationContext,
    ) -> Result<()> {
        if !ctx.options.transform_object_keys {
            return Ok(());
        }
        let mut v = Rewriter { builder: AstBuilder::new(allocator) };
        v.visit_program(program);
        Ok(())
    }
}

struct Rewriter<'a> {
    builder: AstBuilder<'a>,
}

impl<'a> VisitMut<'a> for Rewriter<'a> {
    fn visit_object_property_kind(&mut self, it: &mut ObjectPropertyKind<'a>) {
        walk_mut::walk_object_property_kind(self, it);
        let ObjectPropertyKind::ObjectProperty(prop) = it else { return };
        // Skip getters/setters and methods — they require the original syntactic form.
        if !matches!(prop.kind, PropertyKind::Init) || prop.method {
            return;
        }
        // Already computed → leave alone (the user already chose this form).
        if prop.computed {
            return;
        }
        // Shorthand (`{x}` meaning `{x: x}`) — expanding it changes the value semantics
        // unless we duplicate the identifier on the RHS. Skip in v1.
        if prop.shorthand {
            return;
        }

        // Convert the key to a computed StringLiteral.
        match &prop.key {
            PropertyKey::StaticIdentifier(id) => {
                let name = id.name.as_str().to_string();
                let str_lit = self.builder.str(&name);
                prop.key = PropertyKey::StringLiteral(
                    self.builder.alloc_string_literal(SPAN, str_lit, None),
                );
                prop.computed = true;
            }
            PropertyKey::StringLiteral(_) => {
                // Already a string literal; just mark computed so codegen emits brackets.
                prop.computed = true;
            }
            // Numeric, private, and other key forms are left alone.
            _ => {}
        }
    }
}
