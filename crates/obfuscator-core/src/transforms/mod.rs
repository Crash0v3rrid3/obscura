//! Transform registry and trait.
//!
//! Each transform implements [`TransformStage::apply`] over an oxc [`Program`]
//! plus the shared [`ObfuscationContext`]. Stages run in the order returned by
//! [`registry`], matching upstream's `NodeTransformersRunner` sequence.
//!
//! Adding a transform:
//! 1. Create `transforms/<name>.rs` exporting a `pub struct <Name>;` that implements [`TransformStage`].
//! 2. Add it to [`registry`] at the correct point in the upstream-mirrored order.
//! 3. Wire the gating options check (no-op if disabled) inside the transform's `apply`.
//! 4. Add fixtures under `fixtures/corpus/<name>/` and goldens under `fixtures/golden/<name>/`.
//! 5. Add tests under `crates/obfuscator-core/tests/transform_<name>.rs`.

use oxc_allocator::Allocator;
use oxc_ast::ast::Program;

use crate::context::ObfuscationContext;
use crate::error::Result;

pub mod control_flow_flattening;
pub mod dead_code_injection;
pub mod debug_protection;
pub mod disable_console_output;
pub mod domain_lock;
pub mod numbers_to_expressions;
pub mod rename_identifiers;
pub mod rename_properties;
pub mod self_defending;
pub mod split_strings;
pub mod string_array;
pub mod template;
pub mod transform_object_keys;

/// A single pass over the AST.
pub trait TransformStage: Send + Sync {
    /// Human-readable name; used in error messages and debug output.
    fn name(&self) -> &'static str;

    /// Mutate `program` in place. May read/write `ctx`.
    fn apply<'a>(
        &self,
        allocator: &'a Allocator,
        program: &mut Program<'a>,
        ctx: &mut ObfuscationContext,
    ) -> Result<()>;
}

/// Ordered list of all transform stages. Order is significant and matches upstream.
///
/// Currently empty — Phase 2 will populate this. Phase 0 ships an identity pipeline so the
/// scaffold compiles and the parity harness can establish a baseline.
pub fn registry() -> Vec<Box<dyn TransformStage>> {
    // Order mirrors upstream's `NodeTransformersRunner`. Converting passes run before
    // renaming and string-array extraction; helper-injection passes run last so the
    // helpers wrap the already-obfuscated user code.
    vec![
        // === Converting passes ===
        Box::new(numbers_to_expressions::NumbersToExpressionsTransform),
        Box::new(split_strings::SplitStringsTransform),
        Box::new(transform_object_keys::TransformObjectKeysTransform),
        // === Renaming (must run before string-array so the renamed identifiers go
        // through string-array extraction with their final names) ===
        Box::new(rename_identifiers::RenameIdentifiersTransform),
        Box::new(rename_properties::RenamePropertiesTransform),
        // === Control flow flattening — must run AFTER renaming so the dispatch tables
        // wrap the renamed identifiers, and BEFORE dead-code injection so dead code
        // doesn't end up wrapped in dispatch calls. ===
        Box::new(control_flow_flattening::ControlFlowFlatteningTransform),
        // === Dead code injection — runs after renaming so injected blocks reference
        // the renamed identifiers (and to avoid the dead block bindings being renamed
        // themselves) ===
        Box::new(dead_code_injection::DeadCodeInjectionTransform),
        // === String array (extracts string literals into a top-level table) ===
        Box::new(string_array::StringArrayTransform),
        // === Helper injection (runs last; insertion order matters — last-inserted ends
        // up first in the output, so debug-protection wraps everything else) ===
        Box::new(disable_console_output::DisableConsoleOutputTransform),
        Box::new(self_defending::SelfDefendingTransform),
        Box::new(domain_lock::DomainLockTransform),
        Box::new(debug_protection::DebugProtectionTransform),
    ]
}
