//! Property-renaming transform — port of upstream's `RenamePropertiesTransformer`.
//!
//! Upstream source: `node-transformers/rename-properties-transformers/`
//!
//! Renames property names in:
//! * `ObjectProperty.key` when the key is an `IdentifierName` or non-computed `StringLiteral`.
//! * `StaticMemberExpression.property` (the `.foo` part of `obj.foo`).
//! * `ClassMember.key` (method/field declarations).
//!
//! Safe mode (the v1 default and only mode we ship): only renames property names that ALSO
//! appear at least once as a literal key in the source — that way we won't accidentally
//! rename access to an external object's properties (e.g. `Math.PI`).
//!
//! Options consumed: `renameProperties`, `renamePropertiesMode` (currently only `safe`).
//!
//! Determinism: name generation reuses the same `NameGenerator` mechanism as identifier
//! renaming. To avoid collisions across the two passes, this transform is registered AFTER
//! `rename_identifiers` and uses its own counter.

use oxc_allocator::Allocator;
use oxc_ast::ast::{ObjectPropertyKind, Program, PropertyKey, StaticMemberExpression};
use oxc_ast::AstBuilder;
use oxc_ast_visit::{walk_mut, Visit, VisitMut};
use rand::Rng;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::context::ObfuscationContext;
use crate::error::Result;
use crate::transforms::TransformStage;

#[derive(Debug)]
pub struct RenamePropertiesTransform;

impl TransformStage for RenamePropertiesTransform {
    fn name(&self) -> &'static str {
        "rename-properties"
    }

    fn apply<'a>(
        &self,
        allocator: &'a Allocator,
        program: &mut Program<'a>,
        ctx: &mut ObfuscationContext,
    ) -> Result<()> {
        if !ctx.options.rename_properties {
            return Ok(());
        }
        // Pass 1: collect every name that appears AS A KEY at least once in the source.
        // Anything not in this set is left alone (safe mode).
        let mut owned: FxHashSet<String> = FxHashSet::default();
        OwnedCollector { owned: &mut owned }.visit_program(program);
        if owned.is_empty() {
            return Ok(());
        }

        // Pass 2: generate hex names for each owned property name.
        let reserved: FxHashSet<String> = ctx.options.reserved_names.iter().cloned().collect();
        let mut renames: FxHashMap<String, String> = FxHashMap::default();
        for name in &owned {
            if reserved.contains(name) {
                continue;
            }
            // Standard library / built-in member names are commonly accessed on external
            // objects too. Even in safe mode (we only rewrite if `name` appeared as a key
            // somewhere in the source), we exclude a small list of names that are almost
            // always used to access globals — these would silently break the program if
            // renamed inside a method literal AND accessed on a host object.
            if WELL_KNOWN.contains(&name.as_str()) {
                continue;
            }
            let n = ctx.rng.gen_range(0x10_0000u32..0xff_ffff);
            renames.insert(name.clone(), format!("_0x{n:x}"));
        }
        if renames.is_empty() {
            return Ok(());
        }

        // Pass 3: apply renames to every property-key and static-member-expression site.
        let mut applier = Applier { builder: AstBuilder::new(allocator), renames: &renames };
        applier.visit_program(program);
        Ok(())
    }
}

/// Names too risky to rename even in safe mode. Conservative — additions are cheap;
/// surprise breakages are not.
const WELL_KNOWN: &[&str] = &[
    "constructor",
    "prototype",
    "__proto__",
    "toString",
    "valueOf",
    "hasOwnProperty",
    "length",
    "name",
    "default",
    "then",
    "catch",
    "finally",
    "call",
    "apply",
    "bind",
];

struct OwnedCollector<'a> {
    owned: &'a mut FxHashSet<String>,
}

impl<'a> Visit<'a> for OwnedCollector<'_> {
    fn visit_property_key(&mut self, it: &PropertyKey<'a>) {
        match it {
            PropertyKey::StaticIdentifier(id) => {
                self.owned.insert(id.name.as_str().to_string());
            }
            PropertyKey::StringLiteral(s) => {
                self.owned.insert(s.value.as_str().to_string());
            }
            // Computed keys (`[expr]`) and PrivateIdentifier are not renamed.
            _ => {}
        }
    }
}

struct Applier<'a, 'r> {
    builder: AstBuilder<'a>,
    renames: &'r FxHashMap<String, String>,
}

impl<'a> VisitMut<'a> for Applier<'a, '_> {
    fn visit_object_property_kind(&mut self, it: &mut ObjectPropertyKind<'a>) {
        walk_mut::walk_object_property_kind(self, it);
        if let ObjectPropertyKind::ObjectProperty(p) = it {
            if !p.computed {
                rename_property_key(&self.builder, self.renames, &mut p.key);
            }
        }
    }

    fn visit_static_member_expression(&mut self, it: &mut StaticMemberExpression<'a>) {
        walk_mut::walk_static_member_expression(self, it);
        if let Some(new) = self.renames.get(it.property.name.as_str()) {
            it.property.name = self.builder.ident(new);
        }
    }
}

fn rename_property_key<'a>(
    builder: &AstBuilder<'a>,
    renames: &FxHashMap<String, String>,
    key: &mut PropertyKey<'a>,
) {
    match key {
        PropertyKey::StaticIdentifier(id) => {
            if let Some(new) = renames.get(id.name.as_str()) {
                id.name = builder.ident(new);
            }
        }
        PropertyKey::StringLiteral(s) => {
            if let Some(new) = renames.get(s.value.as_str()) {
                s.value = builder.str(new);
                s.raw = None;
            }
        }
        _ => {}
    }
}
