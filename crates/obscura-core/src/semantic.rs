//! Thin wrapper over `oxc_semantic::SemanticBuilder` so transforms get scope/symbol info
//! without each one re-implementing the build call.
//!
//! `Semantic<'a>` borrows from `Program<'a>`, so the typical use is:
//! ```ignore
//! let info = {
//!     let semantic = build(&*program);
//!     collect_scope_info(&semantic) // copy out what you need
//! };
//! // semantic dropped; &mut program is usable again
//! ```

use oxc_ast::ast::Program;
use oxc_diagnostics::{OxcDiagnostic, Severity};
use oxc_semantic::{Semantic, SemanticBuilder};

use crate::error::{ObfuscationError, Result};

/// Build a `Semantic` model for `program`. Returns the semantic data and any non-fatal diagnostics.
pub fn build<'a>(program: &'a Program<'a>) -> Result<(Semantic<'a>, Vec<OxcDiagnostic>)> {
    let ret = SemanticBuilder::new().with_check_syntax_error(true).build(program);
    // Treat parse-level "errors" as fatal so transforms don't operate on broken trees.
    if ret.errors.iter().any(|d| d.severity == Severity::Error) {
        let msg =
            ret.errors.iter().map(std::string::ToString::to_string).collect::<Vec<_>>().join("; ");
        return Err(ObfuscationError::Semantic(msg));
    }
    Ok((ret.semantic, ret.errors))
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxc_allocator::Allocator;
    use oxc_parser::Parser;
    use oxc_span::SourceType;

    #[test]
    fn semantic_builds_for_simple_program() {
        let allocator = Allocator::default();
        let ret = Parser::new(&allocator, "const x = 1;", SourceType::default()).parse();
        assert!(ret.errors.is_empty());
        let (semantic, diagnostics) = build(&ret.program).expect("semantic");
        assert!(diagnostics.is_empty());
        // Sanity: at least one symbol exists.
        assert!(semantic.scoping().symbol_ids().count() >= 1);
    }
}
