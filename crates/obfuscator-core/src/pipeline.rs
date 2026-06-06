//! Top-level obfuscation pipeline: parse → semantic → transform stages → codegen.
//!
//! Transform ordering mirrors upstream's `NodeTransformersRunner`. See
//! [`docs/ARCHITECTURE.md`](../../../docs/ARCHITECTURE.md) for the full sequence.

use oxc_allocator::Allocator;
use oxc_codegen::{Codegen, CodegenOptions};
use oxc_parser::Parser;
use oxc_span::SourceType;

use crate::context::ObfuscationContext;
use crate::error::{ObfuscationError, Result};
use crate::options::ObfuscatorOptions;
use crate::transforms;

/// Output of [`obfuscate`].
#[derive(Debug, Clone)]
pub struct ObfuscationOutput {
    pub code: String,
    pub source_map: Option<String>,
    pub identifier_names_cache: serde_json::Value,
}

/// Obfuscate a JavaScript source string. Top-level public entry.
///
/// Pipeline:
/// 1. Parse with oxc.
/// 2. Run semantic analysis (scope resolution — required for identifier renaming).
/// 3. Apply transform stages in upstream's documented order.
/// 4. Emit code with [`oxc_codegen`].
pub fn obfuscate(source: &str, options: ObfuscatorOptions) -> Result<ObfuscationOutput> {
    options.validate()?;

    let allocator = Allocator::default();
    let source_type = SourceType::default(); // ESM, JS — matches upstream Acorn default
    let parse_result = Parser::new(&allocator, source, source_type).parse();

    if !parse_result.errors.is_empty() {
        let msg = parse_result
            .errors
            .iter()
            .map(std::string::ToString::to_string)
            .collect::<Vec<_>>()
            .join("; ");
        return Err(ObfuscationError::Parse(msg));
    }

    let mut program = parse_result.program;
    let mut ctx = ObfuscationContext::new(options, source);

    for stage in transforms::registry() {
        stage.apply(&allocator, &mut program, &mut ctx)?;
    }

    let codegen_opts = CodegenOptions {
        minify: ctx.options.compact,
        // Upstream's escodegen prefers single quotes; match it for closer parity.
        single_quote: true,
        comments: oxc_codegen::CommentOptions::disabled(),
        ..CodegenOptions::default()
    };
    let codegen_result = Codegen::new().with_options(codegen_opts).build(&program);

    Ok(ObfuscationOutput {
        code: codegen_result.code,
        source_map: None, // populated by the source-map transform in Phase 2
        identifier_names_cache: serde_json::to_value(&ctx.identifier_cache)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_program_is_obfuscation_safe() {
        let out = obfuscate("", ObfuscatorOptions::default()).expect("obfuscate empty");
        assert!(out.code.is_empty() || out.code.trim().is_empty());
    }

    #[test]
    fn syntax_error_is_reported_not_panicked() {
        let err = obfuscate("let let let;", ObfuscatorOptions::default()).unwrap_err();
        assert!(matches!(err, ObfuscationError::Parse(_)));
    }

    #[test]
    fn identity_pipeline_is_runnable() {
        // With no transforms registered yet (Phase 0), output should be valid JS that
        // resembles the input (subject to oxc's compact codegen).
        let out = obfuscate("const x = 1; console.log(x);", ObfuscatorOptions::default())
            .expect("obfuscate trivial program");
        assert!(out.code.contains("console.log"));
    }
}
