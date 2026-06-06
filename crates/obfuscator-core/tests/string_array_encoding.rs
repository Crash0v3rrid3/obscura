#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::doc_markdown)]
//! Integration tests for string-array encoding (base64, rc4).
//!
//! The Rust tests verify that the encoded entries appear in the output and that
//! the original literal does NOT — i.e. the encoding actually obfuscates. End-to-end
//! execution via Node is verified manually via CLI smoke tests; running Node from
//! Cargo tests adds a heavyweight dependency that we keep out of the unit suite.

use obfuscator_core::options::StringArrayEncoding;
use obfuscator_core::{obfuscate, ObfuscatorOptions};

fn base() -> ObfuscatorOptions {
    let mut o = ObfuscatorOptions::default();
    o.seed = 1;
    o.compact = true;
    o.simplify = false;
    o.rename_globals = false;
    o.string_array = true;
    o.string_array_threshold = 1.0;
    o
}

#[test]
fn none_encoding_keeps_strings_visible() {
    let mut o = base();
    o.string_array_encoding = vec![StringArrayEncoding::None];
    let out = obfuscate("const x = 'visible_marker';", o).expect("obfuscate");
    assert!(
        out.code.contains("visible_marker"),
        "no-encoding should leave string visible: {}",
        out.code
    );
    assert!(
        !out.code.contains("__obf_b64_decode"),
        "decoder polyfill should be omitted: {}",
        out.code
    );
}

#[test]
fn base64_encoding_hides_string_and_emits_polyfill() {
    let mut o = base();
    o.string_array_encoding = vec![StringArrayEncoding::Base64];
    let out = obfuscate("const x = 'sentinel_value_123';", o).expect("obfuscate");
    assert!(!out.code.contains("sentinel_value_123"), "base64 should hide original: {}", out.code);
    // Base64 of "sentinel_value_123" is `c2VudGluZWxfdmFsdWVfMTIz` — match a prefix.
    assert!(out.code.contains("c2VudGluZWxfdmFsdWVfMTIz"), "base64 entry missing: {}", out.code);
    assert!(out.code.contains("__obf_b64_decode"), "decoder polyfill missing: {}", out.code);
    assert!(out.code.contains("atob"), "atob branch missing: {}", out.code);
}

#[test]
fn rc4_encoding_hides_string_and_carries_key() {
    let mut o = base();
    o.string_array_encoding = vec![StringArrayEncoding::Rc4];
    let out = obfuscate("const x = 'sentinel_value_xyz';", o).expect("obfuscate");
    assert!(!out.code.contains("sentinel_value_xyz"), "rc4 should hide original: {}", out.code);
    // The wrapper must reference an RC4 decryption routine.
    assert!(out.code.contains("charCodeAt"), "RC4 key-mix loop missing: {}", out.code);
    // Polyfill is required for base64-wrapped ciphertext.
    assert!(out.code.contains("__obf_b64_decode"), "decoder polyfill missing: {}", out.code);
}

#[test]
fn rc4_encryption_is_deterministic_given_seed() {
    let mut o1 = base();
    o1.string_array_encoding = vec![StringArrayEncoding::Rc4];
    let mut o2 = o1.clone();
    o2.seed = 1; // same as o1.seed
    let a = obfuscate("const x = 'abc';", o1).expect("obfuscate1");
    let b = obfuscate("const x = 'abc';", o2).expect("obfuscate2");
    assert_eq!(a.code, b.code, "same seed should produce identical RC4 output");
}
