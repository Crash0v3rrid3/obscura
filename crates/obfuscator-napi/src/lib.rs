//! Node.js bindings. JS API matches upstream's:
//!     `const { obfuscate } = require('rust-javascript-obfuscator');`
//!     `obfuscate(source, options).getObfuscatedCode();`
//!
//! For Phase 0 we expose a minimal `obfuscate(source, optionsJson)` that returns the code
//! string. Phase 3 expands to the full ObfuscationResult-style object.

#![deny(clippy::unwrap_used, clippy::expect_used)]

use napi::Error as NapiError;
use napi_derive::napi;
use obfuscator_core::{obfuscate as core_obfuscate, ObfuscatorOptions};

#[napi]
pub fn obfuscate(source: String, options_json: Option<String>) -> Result<String, NapiError> {
    let options: ObfuscatorOptions = match options_json {
        Some(raw) => serde_json::from_str(&raw)
            .map_err(|e| NapiError::from_reason(format!("invalid options JSON: {e}")))?,
        None => ObfuscatorOptions::default(),
    };
    let out = core_obfuscate(&source, options)
        .map_err(|e| NapiError::from_reason(format!("obfuscation failed: {e}")))?;
    Ok(out.code)
}
