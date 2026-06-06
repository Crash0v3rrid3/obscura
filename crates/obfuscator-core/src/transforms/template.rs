//! Shared helper for template-injection transforms.
//!
//! Upstream's "custom code helpers" (self-defending, debug-protection, disable-console,
//! domain-lock) all work the same way: parse a small JavaScript template, optionally
//! parametrize it with runtime values (callee names, domain list, intervals), then
//! prepend the resulting statements to the program body so the helper runs before any
//! user code.
//!
//! Upstream additionally re-obfuscates the helper template with the same options applied
//! to user code (so identifier renaming and string-array extraction run over the helper).
//! For now we inject the raw template — the helper still defends the code, it's just not
//! obfuscated itself. A follow-up will re-run the transform pipeline on each helper.

use oxc_allocator::Allocator;
use oxc_ast::ast::{Program, Statement};
use oxc_parser::Parser;
use oxc_span::SourceType;

use crate::error::{ObfuscationError, Result};

/// Parse `source` as a JS module and prepend each top-level statement to `program.body`,
/// preserving relative order between injected statements.
pub fn inject_prelude<'a>(
    allocator: &'a Allocator,
    program: &mut Program<'a>,
    source: &'a str,
) -> Result<()> {
    let parsed = Parser::new(allocator, source, SourceType::default()).parse();
    if !parsed.errors.is_empty() {
        let msg = parsed
            .errors
            .iter()
            .map(std::string::ToString::to_string)
            .collect::<Vec<_>>()
            .join("; ");
        return Err(ObfuscationError::Parse(format!("template parse error: {msg}")));
    }
    // Insert at the beginning of program.body. Reverse the injected statements then
    // insert each at position 0 so the final order matches the template's source order.
    let mut injected: Vec<Statement<'a>> = parsed.program.body.into_iter().collect();
    while let Some(stmt) = injected.pop() {
        program.body.insert(0, stmt);
    }
    Ok(())
}

/// Same as [`inject_prelude`] but the source must outlive `'a` because it's allocated
/// into the allocator first.
pub fn inject_prelude_owned<'a>(
    allocator: &'a Allocator,
    program: &mut Program<'a>,
    source: &str,
) -> Result<()> {
    let bumped: &'a str = allocator.alloc_str(source);
    inject_prelude(allocator, program, bumped)
}
