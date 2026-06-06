//! Node.js bindings. JS API matches upstream's `javascript-obfuscator`:
//!
//! ```js
//! const JavaScriptObfuscator = require('rust-javascript-obfuscator');
//! const result = JavaScriptObfuscator.obfuscate(source, options);
//! result.getObfuscatedCode();
//! result.getSourceMap();
//! result.getIdentifierNamesCache();
//!
//! const results = JavaScriptObfuscator.obfuscateMultiple({ a: srcA, b: srcB }, options);
//! results.a.getObfuscatedCode();
//! ```
//!
//! Options are accepted as a plain JS object and converted via `serde_json::Value` into
//! [`ObfuscatorOptions`]. JS-side naming follows the upstream camelCase convention.

#![deny(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashMap;

use napi::bindgen_prelude::*;
use napi_derive::napi;
use obfuscator_core::{obfuscate as core_obfuscate, ObfuscatorOptions};
use serde_json::Value as JsonValue;

/// Result of a single obfuscation, mirroring upstream's `ObfuscationResult`.
#[napi]
pub struct ObfuscationResult {
    code: String,
    source_map: Option<String>,
    identifier_names_cache: JsonValue,
}

#[napi]
impl ObfuscationResult {
    /// Return the obfuscated source code.
    #[napi]
    pub fn get_obfuscated_code(&self) -> String {
        self.code.clone()
    }

    /// Return the source map as a JSON string, or empty string if none was produced.
    #[napi]
    pub fn get_source_map(&self) -> String {
        self.source_map.clone().unwrap_or_default()
    }

    /// Return the identifier names cache as a plain JS object.
    #[napi]
    pub fn get_identifier_names_cache(&self) -> JsonValue {
        self.identifier_names_cache.clone()
    }

    /// `toString()` returns the obfuscated code, matching upstream behavior.
    #[napi(js_name = "toString")]
    pub fn to_string_js(&self) -> String {
        self.code.clone()
    }
}

fn parse_options(options: Option<JsonValue>) -> Result<ObfuscatorOptions> {
    match options {
        Some(v) if !v.is_null() => serde_json::from_value(v)
            .map_err(|e| Error::from_reason(format!("invalid options: {e}"))),
        _ => Ok(ObfuscatorOptions::default()),
    }
}

fn run(source: &str, opts: ObfuscatorOptions) -> Result<ObfuscationResult> {
    let out = core_obfuscate(source, opts)
        .map_err(|e| Error::from_reason(format!("obfuscation failed: {e}")))?;
    Ok(ObfuscationResult {
        code: out.code,
        source_map: out.source_map,
        identifier_names_cache: out.identifier_names_cache,
    })
}

/// Obfuscate a single source string.
#[napi]
pub fn obfuscate(source: String, options: Option<JsonValue>) -> Result<ObfuscationResult> {
    let opts = parse_options(options)?;
    run(&source, opts)
}

/// Obfuscate a map of `{ key: source }` entries, preserving keys.
///
/// Upstream accepts the same shape and returns a map of `{ key: ObfuscationResult }`.
#[napi]
pub fn obfuscate_multiple(
    sources: HashMap<String, String>,
    options: Option<JsonValue>,
) -> Result<HashMap<String, ObfuscationResult>> {
    let opts = parse_options(options)?;
    let mut out = HashMap::with_capacity(sources.len());
    for (k, src) in sources {
        let result = run(&src, opts.clone())?;
        out.insert(k, result);
    }
    Ok(out)
}
