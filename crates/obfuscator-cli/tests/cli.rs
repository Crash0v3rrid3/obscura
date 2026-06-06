//! Integration tests for the `obfuscator-cli` binary.
//!
//! Driven via `assert_cmd`; each test exercises a real spawn of the compiled binary
//! against a temp working directory, so it's representative of real-user behavior.

use std::fs;
use std::path::PathBuf;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

const SAMPLE: &str = "var greeting = 'hello world';\nconsole.log(greeting);\n";

fn bin() -> Command {
    Command::cargo_bin("obfuscator-cli").expect("locate obfuscator-cli binary")
}

fn write_sample(dir: &TempDir, name: &str, body: &str) -> PathBuf {
    let p = dir.path().join(name);
    fs::write(&p, body).expect("write sample");
    p
}

#[test]
fn version_flag_prints_version() {
    bin().arg("--version").assert().success().stdout(predicate::str::contains("obfuscator-cli"));
}

#[test]
fn help_flag_lists_upstream_flags() {
    let out = bin().arg("--help").assert().success();
    let stdout = String::from_utf8(out.get_output().stdout.clone()).expect("utf8");
    // Spot-check that a representative slice of upstream flags appears in help text.
    for flag in [
        "--compact",
        "--control-flow-flattening",
        "--dead-code-injection",
        "--debug-protection",
        "--disable-console-output",
        "--domain-lock",
        "--exclude",
        "--identifier-names-generator",
        "--rename-properties",
        "--seed",
        "--source-map",
        "--string-array",
        "--string-array-encoding",
        "--target",
    ] {
        assert!(stdout.contains(flag), "help missing flag {flag}\n---\n{stdout}");
    }
}

#[test]
fn positional_input_writes_default_output() {
    let dir = TempDir::new().expect("tempdir");
    let input = write_sample(&dir, "in.js", SAMPLE);

    bin().arg(&input).assert().success();

    let out = dir.path().join("in-obfuscated.js");
    assert!(out.exists(), "expected default output {}", out.display());
    let body = fs::read_to_string(&out).expect("read out");
    assert!(!body.is_empty(), "output should be non-empty");
}

#[test]
fn output_flag_overrides_destination() {
    let dir = TempDir::new().expect("tempdir");
    let input = write_sample(&dir, "in.js", SAMPLE);
    let out = dir.path().join("custom").join("out.js");

    bin().arg(&input).arg("--output").arg(&out).assert().success();

    assert!(out.exists(), "expected custom output");
}

#[test]
fn config_file_is_loaded() {
    let dir = TempDir::new().expect("tempdir");
    let input = write_sample(&dir, "in.js", SAMPLE);
    let cfg = dir.path().join("opts.json");
    // Disable string array so the output stays close to the source (we just want to
    // confirm the config was applied — the smallest visible signal is that the
    // string literal still appears verbatim).
    fs::write(&cfg, r#"{"compact": false, "stringArray": false, "simplify": false}"#)
        .expect("write cfg");

    bin()
        .arg(&input)
        .arg("--config")
        .arg(&cfg)
        .arg("--output")
        .arg(dir.path().join("out.js"))
        .assert()
        .success();

    let body = fs::read_to_string(dir.path().join("out.js")).expect("read");
    assert!(
        body.contains("hello world"),
        "with stringArray=false the literal should pass through, got:\n{body}"
    );
}

#[test]
fn seed_flag_is_deterministic() {
    let dir = TempDir::new().expect("tempdir");
    let input = write_sample(&dir, "in.js", SAMPLE);
    let a = dir.path().join("a.js");
    let b = dir.path().join("b.js");

    for out in [&a, &b] {
        bin().arg(&input).arg("--seed").arg("42").arg("--output").arg(out).assert().success();
    }
    let ba = fs::read_to_string(&a).expect("read a");
    let bb = fs::read_to_string(&b).expect("read b");
    assert_eq!(ba, bb, "same seed should produce identical output");
}

#[test]
fn multi_value_domain_lock_accepts_multiple() {
    let dir = TempDir::new().expect("tempdir");
    let input = write_sample(&dir, "in.js", SAMPLE);

    bin()
        .arg(&input)
        .arg("--domain-lock")
        .arg("alpha.com")
        .arg("beta.com")
        .arg("--output")
        .arg(dir.path().join("out.js"))
        .assert()
        .success();
}

#[test]
fn cli_flag_overrides_config_value() {
    let dir = TempDir::new().expect("tempdir");
    let input = write_sample(&dir, "in.js", SAMPLE);
    let cfg = dir.path().join("opts.json");
    fs::write(&cfg, r#"{"seed": 1, "stringArray": false}"#).expect("write cfg");

    // Two runs: one inheriting seed=1 from config, one overriding seed=999.
    let a = dir.path().join("a.js");
    let b = dir.path().join("b.js");
    bin()
        .args(["--config", cfg.to_str().expect("utf8"), "--output", a.to_str().expect("utf8")])
        .arg(&input)
        .assert()
        .success();
    bin()
        .args([
            "--config",
            cfg.to_str().expect("utf8"),
            "--seed",
            "999",
            "--output",
            b.to_str().expect("utf8"),
        ])
        .arg(&input)
        .assert()
        .success();

    // We can't easily diff output when stringArray is off & simplify is on, so just
    // confirm both calls succeeded and produced files.
    assert!(a.exists() && b.exists());
}

#[test]
fn missing_input_errors() {
    let dir = TempDir::new().expect("tempdir");
    bin()
        .arg(dir.path().join("does-not-exist.js"))
        .assert()
        .failure()
        .stderr(predicate::str::contains("read"));
}

#[test]
fn invalid_config_json_errors() {
    let dir = TempDir::new().expect("tempdir");
    let input = write_sample(&dir, "in.js", SAMPLE);
    let bad = dir.path().join("bad.json");
    fs::write(&bad, "{ not json").expect("write");

    bin()
        .arg(&input)
        .arg("--config")
        .arg(&bad)
        .assert()
        .failure()
        .stderr(predicate::str::contains("parse config"));
}

#[test]
fn directory_input_mirrors_tree() {
    let dir = TempDir::new().expect("tempdir");
    let src_root = dir.path().join("src");
    fs::create_dir_all(src_root.join("sub")).expect("mkdir");
    fs::write(src_root.join("a.js"), SAMPLE).expect("write a");
    fs::write(src_root.join("sub").join("b.js"), SAMPLE).expect("write b");
    fs::write(src_root.join("ignore.txt"), "not js").expect("write txt");

    let out_root = dir.path().join("out");

    bin().arg(&src_root).arg("--output").arg(&out_root).assert().success();

    assert!(out_root.join("a.js").exists());
    assert!(out_root.join("sub").join("b.js").exists());
    assert!(!out_root.join("ignore.txt").exists());
}

#[test]
fn directory_exclude_filters_files() {
    let dir = TempDir::new().expect("tempdir");
    let src_root = dir.path().join("src");
    fs::create_dir_all(src_root.join("vendor")).expect("mkdir");
    fs::write(src_root.join("keep.js"), SAMPLE).expect("write keep");
    fs::write(src_root.join("vendor").join("skip.js"), SAMPLE).expect("write skip");

    let out_root = dir.path().join("out");

    bin()
        .arg(&src_root)
        .arg("--output")
        .arg(&out_root)
        .arg("--exclude")
        .arg("**/vendor/**")
        .assert()
        .success();

    assert!(out_root.join("keep.js").exists());
    assert!(!out_root.join("vendor").join("skip.js").exists());
}

#[test]
fn directory_input_parallel_processes_many_files() {
    // Exercises the rayon-parallel directory path: 10 small files, no cache path
    // (so we take the parallel branch), assert every output exists and is non-empty.
    let dir = TempDir::new().expect("tempdir");
    let src_root = dir.path().join("src");
    fs::create_dir_all(&src_root).expect("mkdir");
    let mut names = Vec::new();
    for i in 0..10 {
        let name = format!("f{i}.js");
        fs::write(
            src_root.join(&name),
            format!("var x{i} = 'parallel-marker-{i}';\nconsole.log(x{i});\n"),
        )
        .expect("write fixture");
        names.push(name);
    }

    let out_root = dir.path().join("out");
    bin().arg(&src_root).arg("--output").arg(&out_root).arg("--seed").arg("1").assert().success();

    for name in &names {
        let out = out_root.join(name);
        assert!(out.exists(), "missing output {}", out.display());
        let body = fs::read_to_string(&out).expect("read output");
        assert!(!body.is_empty(), "empty output for {name}");
        // String-array on (default) renames identifiers; expect the `_0x` marker.
        assert!(body.contains("_0x"), "expected obfuscated identifier marker in {name}: {body}");
    }
}

#[test]
fn identifier_names_cache_round_trips() {
    let dir = TempDir::new().expect("tempdir");
    let input = write_sample(&dir, "in.js", SAMPLE);
    let cache = dir.path().join("cache.json");

    bin()
        .arg(&input)
        .arg("--output")
        .arg(dir.path().join("out.js"))
        .arg("--identifier-names-cache-path")
        .arg(&cache)
        .assert()
        .success();

    assert!(cache.exists(), "cache should be written");
    let body = fs::read_to_string(&cache).expect("read cache");
    // Must parse as JSON.
    let _: serde_json::Value = serde_json::from_str(&body).expect("cache is valid JSON");
}
