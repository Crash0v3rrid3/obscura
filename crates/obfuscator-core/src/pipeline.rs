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

    // Pre-size the arena: oxc AST nodes are typically 5–10× the source byte count, so
    // start with capacity proportional to input size. This avoids the small-default
    // chunk grow-and-reallocate cycle on the parse hot path. Floor at 64 KiB for tiny
    // inputs; cap at 64 MiB to bound pathological pre-allocation.
    const ARENA_MIN: usize = 64 * 1024;
    const ARENA_MAX: usize = 64 * 1024 * 1024;
    let arena_capacity = source.len().saturating_mul(8).max(ARENA_MIN).min(ARENA_MAX);
    let allocator = Allocator::with_capacity(arena_capacity);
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

    // Source maps and heavy AST mutation don't compose cleanly today: our transforms
    // synthesize new nodes with `SPAN::default()` (no source position), which trips an
    // assertion inside oxc_codegen's source-map builder. Disable source maps automatically
    // when any transform that synthesizes nodes is enabled. The user opts back in only
    // when they're running a near-identity pipeline.
    let synthesizes_nodes = ctx.options.string_array
        || ctx.options.control_flow_flattening
        || ctx.options.dead_code_injection
        || ctx.options.numbers_to_expressions
        || ctx.options.split_strings
        || ctx.options.transform_object_keys
        || ctx.options.self_defending
        || ctx.options.debug_protection
        || ctx.options.disable_console_output
        || !ctx.options.domain_lock.is_empty();
    let want_source_map = ctx.options.source_map && !synthesizes_nodes;
    let codegen_opts = CodegenOptions {
        minify: ctx.options.compact,
        // Upstream's escodegen prefers single quotes; match it for closer parity.
        single_quote: true,
        comments: oxc_codegen::CommentOptions::disabled(),
        source_map_path: if want_source_map {
            Some(std::path::PathBuf::from(if ctx.options.source_map_file_name.is_empty() {
                "obfuscated.js"
            } else {
                &ctx.options.source_map_file_name
            }))
        } else {
            None
        },
        ..CodegenOptions::default()
    };
    let codegen_result = Codegen::new().with_options(codegen_opts).build(&program);

    let mut code = codegen_result.code;
    if ctx.options.unicode_escape_sequence {
        code = crate::unicode_escape::escape_strings(&code);
    }
    let source_map: Option<String> = if want_source_map {
        codegen_result.map.as_ref().map(oxc_sourcemap::OwnedSourceMap::to_json_string)
    } else {
        None
    };

    // Inline mode: append a //# sourceMappingURL=data:... comment to the code.
    if want_source_map && ctx.options.source_map_mode == crate::options::SourceMapMode::Inline {
        if let Some(map_json) = &source_map {
            use base64::Engine as _;
            // Base64 output length is exactly known: 4 * ceil(n / 3). Pre-size the
            // String to avoid the realloc cycle inside `encode_string`.
            let b64_len = map_json.len().div_ceil(3) * 4;
            let mut b64 = String::with_capacity(b64_len);
            base64::engine::general_purpose::STANDARD.encode_string(map_json.as_bytes(), &mut b64);
            // Header + trailing newline are 49 bytes; reserve a touch more for safety.
            code.reserve(b64.len() + 64);
            code.push_str("\n//# sourceMappingURL=data:application/json;base64,");
            code.push_str(&b64);
            code.push('\n');
        }
    }

    Ok(ObfuscationOutput {
        code,
        source_map,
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
