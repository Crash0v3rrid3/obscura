//! WebAssembly bindings for `rust-javascript-obfuscator`.
//!
//! Exposes two entry points:
//!
//! - [`obfuscate`] — returns a JS object `{ code, sourceMap, identifierNamesCache }`.
//! - [`obfuscate_to_string`] — returns just the obfuscated code, for callers that
//!   don't care about source maps or the identifier-names cache.
//!
//! Options are passed as a JSON string matching `ObfuscatorOptions`. See
//! `crates/obfuscator-core/src/options.rs` for the schema (camelCase serde).

#![deny(clippy::unwrap_used, clippy::expect_used)]

use obfuscator_core::{obfuscate as core_obfuscate, ObfuscationOutput, ObfuscatorOptions};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

/// JS-shaped mirror of [`ObfuscationOutput`]. Serialized via `serde-wasm-bindgen`
/// so JS sees real object properties (not a JSON string).
#[derive(Debug, Clone, Serialize, Deserialize)]
struct JsObfuscationOutput {
    code: String,
    #[serde(rename = "sourceMap")]
    source_map: Option<String>,
    #[serde(rename = "identifierNamesCache")]
    identifier_names_cache: serde_json::Value,
}

impl From<ObfuscationOutput> for JsObfuscationOutput {
    fn from(out: ObfuscationOutput) -> Self {
        Self {
            code: out.code,
            source_map: out.source_map,
            identifier_names_cache: out.identifier_names_cache,
        }
    }
}

#[wasm_bindgen(start)]
pub fn init() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

fn parse_options(options_json: Option<String>) -> Result<ObfuscatorOptions, String> {
    match options_json {
        Some(raw) if !raw.is_empty() => {
            serde_json::from_str(&raw).map_err(|e| format!("invalid options JSON: {e}"))
        }
        _ => Ok(ObfuscatorOptions::default()),
    }
}

fn run(source: &str, options_json: Option<String>) -> Result<JsObfuscationOutput, String> {
    let options = parse_options(options_json)?;
    let out = core_obfuscate(source, options).map_err(|e| format!("obfuscation failed: {e}"))?;
    Ok(out.into())
}

fn to_js_err(msg: String) -> JsError {
    JsError::new(&msg)
}

/// Obfuscate `source` and return a JS object with `code`, `sourceMap`,
/// and `identifierNamesCache` properties.
#[wasm_bindgen]
pub fn obfuscate(source: &str, options_json: Option<String>) -> Result<JsValue, JsError> {
    let out = run(source, options_json).map_err(to_js_err)?;
    serde_wasm_bindgen::to_value(&out)
        .map_err(|e| JsError::new(&format!("failed to serialize output: {e}")))
}

/// Obfuscate `source` and return just the generated code as a string. Convenient
/// when callers don't need the source map or identifier-names cache.
#[wasm_bindgen]
pub fn obfuscate_to_string(source: &str, options_json: Option<String>) -> Result<String, JsError> {
    run(source, options_json).map(|o| o.code).map_err(to_js_err)
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn output_roundtrips_through_json() {
        let original = JsObfuscationOutput {
            code: "var a=1;".to_string(),
            source_map: Some("{\"version\":3}".to_string()),
            identifier_names_cache: serde_json::json!({ "globalIdentifiers": {} }),
        };
        let raw = serde_json::to_string(&original).expect("serialize");
        // Verify the camelCase rename took effect on the wire.
        assert!(raw.contains("sourceMap"));
        assert!(raw.contains("identifierNamesCache"));
        let parsed: JsObfuscationOutput = serde_json::from_str(&raw).expect("deserialize");
        assert_eq!(parsed.code, original.code);
        assert_eq!(parsed.source_map, original.source_map);
        assert_eq!(parsed.identifier_names_cache, original.identifier_names_cache);
    }

    #[test]
    fn parse_options_accepts_none() {
        assert!(parse_options(None).is_ok());
    }

    #[test]
    fn parse_options_accepts_empty_string() {
        assert!(parse_options(Some(String::new())).is_ok());
    }

    #[test]
    fn parse_options_rejects_garbage() {
        assert!(parse_options(Some("{not json".to_string())).is_err());
    }

    #[test]
    fn run_produces_output_for_trivial_source() {
        let out = run("var a = 1;", None).expect("obfuscate");
        assert!(!out.code.is_empty());
    }

    #[test]
    fn run_accepts_options_json() {
        let opts = r#"{"compact":true}"#;
        let out = run("var a = 1;", Some(opts.to_string())).expect("obfuscate");
        assert!(!out.code.is_empty());
    }
}
