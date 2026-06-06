#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::doc_markdown)]
//! Integration test for source-map output via oxc_codegen.

use obfuscator_core::options::SourceMapMode;
use obfuscator_core::{obfuscate, ObfuscatorOptions};

fn base() -> ObfuscatorOptions {
    let mut o = ObfuscatorOptions::default();
    o.seed = 1;
    o.compact = true;
    o.simplify = false;
    o.string_array = false;
    o
}

#[test]
fn off_produces_no_map() {
    let out = obfuscate("const x = 1;", base()).expect("obfuscate");
    assert!(out.source_map.is_none(), "no source map expected when sourceMap=false");
}

#[test]
fn separate_mode_yields_external_json() {
    let mut o = base();
    o.source_map = true;
    o.source_map_mode = SourceMapMode::Separate;
    let out = obfuscate("const x = 1; function f(){return x;}", o).expect("obfuscate");
    let map = out.source_map.expect("source map present");
    assert!(map.contains("\"version\""), "map should be source-map v3 JSON: {map}");
    assert!(map.contains("\"mappings\""), "map should have mappings: {map}");
    // Code should NOT contain a sourceMappingURL comment in separate mode.
    assert!(
        !out.code.contains("sourceMappingURL"),
        "external mode should NOT inline: {}",
        out.code
    );
}

#[test]
fn inline_mode_appends_data_uri_comment() {
    let mut o = base();
    o.source_map = true;
    o.source_map_mode = SourceMapMode::Inline;
    let out = obfuscate("const x = 1;", o).expect("obfuscate");
    assert!(
        out.code.contains("//# sourceMappingURL=data:application/json;base64,"),
        "inline mode should append data-URI comment: {}",
        out.code
    );
    assert!(out.source_map.is_some(), "source map still returned alongside inline");
}
