#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::doc_markdown)]
//! Integration tests for the four template-injection transforms:
//! disable-console-output, self-defending, debug-protection, domain-lock.
//!
//! Each transform injects a guard at the top of the program. We assert:
//! 1. Off-by-default: opt-out leaves the program untouched (semantically).
//! 2. Opt-in injects code (output is larger; output re-parses).
//! 3. The guard's signature appears in the output (specific tokens).

use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_span::SourceType;

use obfuscator_core::{obfuscate, ObfuscatorOptions};

fn base_off() -> ObfuscatorOptions {
    let mut o = ObfuscatorOptions::default();
    o.seed = 1;
    o.compact = true;
    o.simplify = false;
    o.string_array = false;
    o.disable_console_output = false;
    o.self_defending = false;
    o.debug_protection = false;
    o.domain_lock.clear();
    o
}

fn assert_re_parses(code: &str) {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, code, SourceType::default()).parse();
    assert!(
        parsed.errors.is_empty(),
        "output failed re-parse: {:?}\nsource:\n{code}",
        parsed.errors
    );
}

const USER: &str = "const x = 1; console.log(x);";

#[test]
fn disable_console_off_is_noop() {
    let out = obfuscate(USER, base_off()).expect("obfuscate");
    assert!(!out.code.contains("globalObject"), "helper leaked: {}", out.code);
}

#[test]
fn disable_console_on_injects_helper() {
    let mut o = base_off();
    o.disable_console_output = true;
    let out = obfuscate(USER, o).expect("obfuscate");
    assert!(out.code.contains("globalObject") || out.code.contains("console"));
    assert!(out.code.len() > USER.len() * 2, "expected significant prepend");
    assert_re_parses(&out.code);
}

#[test]
fn self_defending_off_is_noop() {
    let out = obfuscate(USER, base_off()).expect("obfuscate");
    assert!(!out.code.contains("regExp"), "self-defending leaked: {}", out.code);
}

#[test]
fn self_defending_on_injects_guard() {
    let mut o = base_off();
    o.self_defending = true;
    let out = obfuscate(USER, o).expect("obfuscate");
    // Look for distinctive markers of the self-defending template.
    assert!(
        out.code.contains("regExp") || out.code.contains("function *"),
        "guard missing: {}",
        out.code
    );
    assert_re_parses(&out.code);
}

#[test]
fn debug_protection_off_is_noop() {
    let out = obfuscate(USER, base_off()).expect("obfuscate");
    assert!(!out.code.contains("startTime"), "debug-protection leaked: {}", out.code);
}

#[test]
fn debug_protection_on_injects_guard() {
    let mut o = base_off();
    o.debug_protection = true;
    let out = obfuscate(USER, o).expect("obfuscate");
    assert!(out.code.contains("debugger") || out.code.contains("startTime"));
    assert_re_parses(&out.code);
}

#[test]
fn debug_protection_with_interval_includes_setinterval() {
    let mut o = base_off();
    o.debug_protection = true;
    o.debug_protection_interval = 4000;
    let out = obfuscate(USER, o).expect("obfuscate");
    assert!(out.code.contains("setInterval"), "interval missing: {}", out.code);
    // oxc compact codegen may render 4000 as `4e3`; accept either.
    assert!(
        out.code.contains("4000") || out.code.contains("4e3"),
        "interval value missing: {}",
        out.code
    );
    assert_re_parses(&out.code);
}

#[test]
fn debug_protection_without_interval_omits_setinterval() {
    let mut o = base_off();
    o.debug_protection = true;
    o.debug_protection_interval = 0;
    let out = obfuscate(USER, o).expect("obfuscate");
    assert!(!out.code.contains("setInterval"), "setInterval present when interval=0: {}", out.code);
    assert_re_parses(&out.code);
}

#[test]
fn domain_lock_empty_is_noop() {
    let out = obfuscate(USER, base_off()).expect("obfuscate");
    assert!(!out.code.contains("hostname"), "domain-lock leaked: {}", out.code);
}

#[test]
fn domain_lock_injects_with_domains() {
    let mut o = base_off();
    o.domain_lock = vec!["example.com".into(), ".sub.example.org".into()];
    o.domain_lock_redirect_url = "https://safe.example/".into();
    let out = obfuscate(USER, o).expect("obfuscate");
    assert!(out.code.contains("hostname"), "hostname check missing: {}", out.code);
    assert!(out.code.contains("example.com"), "domain entry missing: {}", out.code);
    assert!(out.code.contains("https://safe.example/"), "redirect missing: {}", out.code);
    assert_re_parses(&out.code);
}

#[test]
fn helpers_compose_with_user_code() {
    let mut o = base_off();
    o.disable_console_output = true;
    o.self_defending = true;
    o.debug_protection = true;
    o.domain_lock = vec!["example.com".into()];
    let out = obfuscate(USER, o).expect("obfuscate");
    assert_re_parses(&out.code);
    // User code is still present.
    assert!(out.code.contains("console.log") || out.code.contains("console['log']"));
}
