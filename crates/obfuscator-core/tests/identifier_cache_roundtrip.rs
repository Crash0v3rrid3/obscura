#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::doc_markdown)]
//! Tests for the round-trip of `identifierNamesCache`: write side already covered by
//! transform_rename_identifiers; this file exercises the read side.

use obfuscator_core::options::IdentifierNamesGenerator;
use obfuscator_core::{obfuscate, ObfuscatorOptions};
use serde_json::json;

fn base() -> ObfuscatorOptions {
    let mut o = ObfuscatorOptions::default();
    o.seed = 1;
    o.compact = true;
    o.simplify = false;
    o.rename_globals = false;
    o.string_array = false;
    o.identifier_names_generator = IdentifierNamesGenerator::Hexadecimal;
    o
}

#[test]
fn cache_pins_a_specific_rename() {
    let pinned = "_0xDEADBEEF";
    let mut o = base();
    o.identifier_names_cache = Some(json!({ "myLocal": pinned }));
    let src = "function f(){let myLocal = 1; return myLocal;}";
    let out = obfuscate(src, o).expect("obfuscate");
    assert!(out.code.contains(pinned), "pinned name should appear in output; got: {}", out.code);
    assert!(!out.code.contains("myLocal"), "myLocal should still be renamed: {}", out.code);
}

#[test]
fn cache_round_trips_across_two_builds() {
    let src = "function f(){let countA = 1; let countB = 2; return countA + countB;}";
    // First build — no cache passed in.
    let first = obfuscate(src, base()).expect("obfuscate 1");
    // Pull the cache from the first build's output.
    let cache = first.identifier_names_cache.clone();
    let mut o2 = base();
    o2.identifier_names_cache = Some(cache);
    // Bump the seed to force fresh generator state — names should still come from the cache.
    o2.seed = 999_999;
    let second = obfuscate(src, o2).expect("obfuscate 2");
    // Every renamed identifier from build 1 must appear in build 2's output.
    for (orig, renamed) in first.identifier_names_cache.as_object().expect("cache is object") {
        let r = renamed.as_str().expect("string");
        assert!(
            !second.code.contains(orig.as_str()),
            "original name {orig} leaked in build 2: {}",
            second.code
        );
        assert!(
            second.code.contains(r),
            "renamed {orig} -> {r} not preserved in build 2: {}",
            second.code
        );
    }
}
