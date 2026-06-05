//! WebAssembly bindings. Exposes `obfuscate(source: string, optionsJson?: string)`.

#![deny(clippy::unwrap_used, clippy::expect_used)]

use obfuscator_core::{obfuscate as core_obfuscate, ObfuscatorOptions};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn init() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub fn obfuscate(source: &str, options_json: Option<String>) -> Result<String, JsError> {
    let options: ObfuscatorOptions = match options_json {
        Some(raw) => serde_json::from_str(&raw)
            .map_err(|e| JsError::new(&format!("invalid options JSON: {e}")))?,
        None => ObfuscatorOptions::default(),
    };
    let out = core_obfuscate(source, options)
        .map_err(|e| JsError::new(&format!("obfuscation failed: {e}")))?;
    Ok(out.code)
}
