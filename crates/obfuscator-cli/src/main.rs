//! CLI entry point — full upstream `javascript-obfuscator` flag parity.
//!
//! Surface mirrors
//! <https://github.com/javascript-obfuscator/javascript-obfuscator/blob/master/src/cli/JavaScriptObfuscatorCLI.ts>.
//! Boolean flags accept both `--foo` and `--no-foo`. Multi-value flags accept
//! space- or comma-separated values. CLI flags always override values loaded via
//! `--config`.
//!
//! Directory inputs are walked via `walkdir`; `.js` files are obfuscated and the
//! tree is mirrored under `--output` (which must be a directory in that case).
//! `--exclude` patterns are matched against each file's full path using
//! Unix-style globs from the `glob` crate.

use std::ffi::OsStr;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use clap::{ArgAction, Parser, ValueEnum};
use glob::Pattern;
use obfuscator_core::options::{
    IdentifierNamesGenerator, Preset, RenamePropertiesMode, SourceMapMode, SourceMapSourcesMode,
    StringArrayEncoding, StringArrayIndexesType, StringArrayWrappersType, Target,
};
use obfuscator_core::{obfuscate, ObfuscatorOptions};
use rayon::prelude::*;
use walkdir::WalkDir;

/// Drop-in replacement for upstream's `javascript-obfuscator` CLI.
#[derive(Debug, Parser)]
#[command(
    name = "obfuscator-cli",
    version,
    about = "Rust port of javascript-obfuscator",
    long_about = "Obfuscate JavaScript files with the rust-javascript-obfuscator engine. \
                  Accepts every flag from the upstream `javascript-obfuscator` CLI."
)]
struct Cli {
    /// Input file (or directory) to obfuscate. Use `-` to read from stdin.
    input: PathBuf,

    /// Output file or directory. When `<input>` is a directory this MUST also be a directory.
    /// Defaults to `<input>-obfuscated.js` (file mode) or required (directory mode).
    #[arg(short = 'o', long)]
    output: Option<PathBuf>,

    /// Path to a JSON options file (upstream-compatible format). CLI flags override its values.
    #[arg(long)]
    config: Option<PathBuf>,

    // ----- Boolean flags (each supports --foo / --no-foo) -----
    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_compact")]
    compact: bool,
    #[arg(long = "no-compact", action = ArgAction::SetTrue, overrides_with = "compact", hide = true)]
    no_compact: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_control_flow_flattening")]
    control_flow_flattening: bool,
    #[arg(long = "no-control-flow-flattening", action = ArgAction::SetTrue, overrides_with = "control_flow_flattening", hide = true)]
    no_control_flow_flattening: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_dead_code_injection")]
    dead_code_injection: bool,
    #[arg(long = "no-dead-code-injection", action = ArgAction::SetTrue, overrides_with = "dead_code_injection", hide = true)]
    no_dead_code_injection: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_debug_protection")]
    debug_protection: bool,
    #[arg(long = "no-debug-protection", action = ArgAction::SetTrue, overrides_with = "debug_protection", hide = true)]
    no_debug_protection: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_disable_console_output")]
    disable_console_output: bool,
    #[arg(long = "no-disable-console-output", action = ArgAction::SetTrue, overrides_with = "disable_console_output", hide = true)]
    no_disable_console_output: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_ignore_imports")]
    ignore_imports: bool,
    #[arg(long = "no-ignore-imports", action = ArgAction::SetTrue, overrides_with = "ignore_imports", hide = true)]
    no_ignore_imports: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_log")]
    log: bool,
    #[arg(long = "no-log", action = ArgAction::SetTrue, overrides_with = "log", hide = true)]
    no_log: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_numbers_to_expressions")]
    numbers_to_expressions: bool,
    #[arg(long = "no-numbers-to-expressions", action = ArgAction::SetTrue, overrides_with = "numbers_to_expressions", hide = true)]
    no_numbers_to_expressions: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_rename_globals")]
    rename_globals: bool,
    #[arg(long = "no-rename-globals", action = ArgAction::SetTrue, overrides_with = "rename_globals", hide = true)]
    no_rename_globals: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_rename_properties")]
    rename_properties: bool,
    #[arg(long = "no-rename-properties", action = ArgAction::SetTrue, overrides_with = "rename_properties", hide = true)]
    no_rename_properties: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_self_defending")]
    self_defending: bool,
    #[arg(long = "no-self-defending", action = ArgAction::SetTrue, overrides_with = "self_defending", hide = true)]
    no_self_defending: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_simplify")]
    simplify: bool,
    #[arg(long = "no-simplify", action = ArgAction::SetTrue, overrides_with = "simplify", hide = true)]
    no_simplify: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_source_map")]
    source_map: bool,
    #[arg(long = "no-source-map", action = ArgAction::SetTrue, overrides_with = "source_map", hide = true)]
    no_source_map: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_split_strings")]
    split_strings: bool,
    #[arg(long = "no-split-strings", action = ArgAction::SetTrue, overrides_with = "split_strings", hide = true)]
    no_split_strings: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_string_array")]
    string_array: bool,
    #[arg(long = "no-string-array", action = ArgAction::SetTrue, overrides_with = "string_array", hide = true)]
    no_string_array: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_string_array_calls_transform")]
    string_array_calls_transform: bool,
    #[arg(long = "no-string-array-calls-transform", action = ArgAction::SetTrue, overrides_with = "string_array_calls_transform", hide = true)]
    no_string_array_calls_transform: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_string_array_index_shift")]
    string_array_index_shift: bool,
    #[arg(long = "no-string-array-index-shift", action = ArgAction::SetTrue, overrides_with = "string_array_index_shift", hide = true)]
    no_string_array_index_shift: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_string_array_rotate")]
    string_array_rotate: bool,
    #[arg(long = "no-string-array-rotate", action = ArgAction::SetTrue, overrides_with = "string_array_rotate", hide = true)]
    no_string_array_rotate: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_string_array_shuffle")]
    string_array_shuffle: bool,
    #[arg(long = "no-string-array-shuffle", action = ArgAction::SetTrue, overrides_with = "string_array_shuffle", hide = true)]
    no_string_array_shuffle: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_string_array_wrappers_chained_calls")]
    string_array_wrappers_chained_calls: bool,
    #[arg(long = "no-string-array-wrappers-chained-calls", action = ArgAction::SetTrue, overrides_with = "string_array_wrappers_chained_calls", hide = true)]
    no_string_array_wrappers_chained_calls: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_transform_object_keys")]
    transform_object_keys: bool,
    #[arg(long = "no-transform-object-keys", action = ArgAction::SetTrue, overrides_with = "transform_object_keys", hide = true)]
    no_transform_object_keys: bool,

    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_unicode_escape_sequence")]
    unicode_escape_sequence: bool,
    #[arg(long = "no-unicode-escape-sequence", action = ArgAction::SetTrue, overrides_with = "unicode_escape_sequence", hide = true)]
    no_unicode_escape_sequence: bool,

    // ----- Numeric / threshold flags -----
    #[arg(long, value_name = "FLOAT")]
    control_flow_flattening_threshold: Option<f32>,
    #[arg(long, value_name = "FLOAT")]
    dead_code_injection_threshold: Option<f32>,
    #[arg(long, value_name = "MS")]
    debug_protection_interval: Option<u32>,
    #[arg(long, value_name = "INT")]
    split_strings_chunk_length: Option<u32>,
    #[arg(long, value_name = "FLOAT")]
    string_array_calls_transform_threshold: Option<f32>,
    #[arg(long, value_name = "FLOAT")]
    string_array_threshold: Option<f32>,
    #[arg(long, value_name = "INT")]
    string_array_wrappers_count: Option<u32>,
    #[arg(long, value_name = "INT")]
    string_array_wrappers_parameters_max_count: Option<u32>,
    #[arg(long, value_name = "INT")]
    seed: Option<i64>,

    // ----- Single-value strings -----
    #[arg(long, value_name = "URL")]
    domain_lock_redirect_url: Option<String>,
    #[arg(long, value_name = "PATH")]
    identifier_names_cache_path: Option<PathBuf>,
    #[arg(long, value_name = "PREFIX")]
    identifiers_prefix: Option<String>,
    #[arg(long, value_name = "URL")]
    source_map_base_url: Option<String>,
    #[arg(long, value_name = "FILE")]
    source_map_file_name: Option<String>,

    // ----- Multi-value flags -----
    #[arg(long, value_name = "DOMAIN", num_args = 1.., value_delimiter = ',')]
    domain_lock: Option<Vec<String>>,
    #[arg(long, value_name = "GLOB", num_args = 1.., value_delimiter = ',')]
    exclude: Option<Vec<String>>,
    #[arg(long, value_name = "STRING", num_args = 1.., value_delimiter = ',')]
    force_transform_strings: Option<Vec<String>>,
    #[arg(long, value_name = "WORD", num_args = 1.., value_delimiter = ',')]
    identifiers_dictionary: Option<Vec<String>>,
    #[arg(long, value_name = "NAME", num_args = 1.., value_delimiter = ',')]
    reserved_names: Option<Vec<String>>,
    #[arg(long, value_name = "STRING", num_args = 1.., value_delimiter = ',')]
    reserved_strings: Option<Vec<String>>,
    #[arg(long, value_name = "MODE", num_args = 1.., value_delimiter = ',', value_enum)]
    string_array_encoding: Option<Vec<CliStringArrayEncoding>>,
    #[arg(long, value_name = "TYPE", num_args = 1.., value_delimiter = ',', value_enum)]
    string_array_indexes_type: Option<Vec<CliStringArrayIndexesType>>,

    // ----- Enum / choice flags -----
    #[arg(long, value_enum)]
    identifier_names_generator: Option<CliIdentifierNamesGenerator>,
    #[arg(long, value_enum)]
    options_preset: Option<CliPreset>,
    #[arg(long, value_enum)]
    rename_properties_mode: Option<CliRenamePropertiesMode>,
    #[arg(long, value_enum)]
    source_map_mode: Option<CliSourceMapMode>,
    #[arg(long, value_enum)]
    source_map_sources_mode: Option<CliSourceMapSourcesMode>,
    #[arg(long, value_enum)]
    string_array_wrappers_type: Option<CliStringArrayWrappersType>,
    #[arg(long, value_enum)]
    target: Option<CliTarget>,
}

// ----- Local enum mirrors so we can derive `ValueEnum` (upstream uses kebab-case). -----

macro_rules! cli_enum {
    ($cli:ident => $core:ty { $($var:ident => $cv:ident),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, ValueEnum)]
        #[clap(rename_all = "kebab-case")]
        enum $cli { $($var),+ }
        impl From<$cli> for $core {
            fn from(v: $cli) -> Self {
                match v { $($cli::$var => <$core>::$cv),+ }
            }
        }
    };
}

cli_enum!(CliTarget => Target {
    Browser => Browser,
    BrowserNoEval => BrowserNoEval,
    Node => Node,
});
cli_enum!(CliIdentifierNamesGenerator => IdentifierNamesGenerator {
    Hexadecimal => Hexadecimal,
    Mangled => Mangled,
    MangledShuffled => MangledShuffled,
    Dictionary => Dictionary,
});
cli_enum!(CliPreset => Preset {
    Default => Default,
    LowObfuscation => LowObfuscation,
    MediumObfuscation => MediumObfuscation,
    HighObfuscation => HighObfuscation,
});
cli_enum!(CliRenamePropertiesMode => RenamePropertiesMode {
    Safe => Safe,
    Unsafe => Unsafe,
});
cli_enum!(CliSourceMapMode => SourceMapMode {
    Separate => Separate,
    Inline => Inline,
});
cli_enum!(CliSourceMapSourcesMode => SourceMapSourcesMode {
    SourcesContent => SourcesContent,
    Sources => Sources,
});
cli_enum!(CliStringArrayWrappersType => StringArrayWrappersType {
    Variable => Variable,
    Function => Function,
});
cli_enum!(CliStringArrayEncoding => StringArrayEncoding {
    None => None,
    Base64 => Base64,
    Rc4 => Rc4,
});
cli_enum!(CliStringArrayIndexesType => StringArrayIndexesType {
    HexadecimalNumber => HexadecimalNumber,
    HexadecimalNumericSeparator => HexadecimalNumericSeparator,
});

/// Merge CLI overrides on top of a base `ObfuscatorOptions`.
fn apply_overrides(opts: &mut ObfuscatorOptions, cli: &Cli) {
    macro_rules! tristate {
        ($field:ident, $pos:ident, $neg:ident) => {
            if cli.$pos {
                opts.$field = true;
            } else if cli.$neg {
                opts.$field = false;
            }
        };
    }
    tristate!(compact, compact, no_compact);
    tristate!(control_flow_flattening, control_flow_flattening, no_control_flow_flattening);
    tristate!(dead_code_injection, dead_code_injection, no_dead_code_injection);
    tristate!(debug_protection, debug_protection, no_debug_protection);
    tristate!(disable_console_output, disable_console_output, no_disable_console_output);
    tristate!(ignore_imports, ignore_imports, no_ignore_imports);
    tristate!(log, log, no_log);
    tristate!(numbers_to_expressions, numbers_to_expressions, no_numbers_to_expressions);
    tristate!(rename_globals, rename_globals, no_rename_globals);
    tristate!(rename_properties, rename_properties, no_rename_properties);
    tristate!(self_defending, self_defending, no_self_defending);
    tristate!(simplify, simplify, no_simplify);
    tristate!(source_map, source_map, no_source_map);
    tristate!(split_strings, split_strings, no_split_strings);
    tristate!(string_array, string_array, no_string_array);
    tristate!(
        string_array_calls_transform,
        string_array_calls_transform,
        no_string_array_calls_transform
    );
    tristate!(string_array_index_shift, string_array_index_shift, no_string_array_index_shift);
    tristate!(string_array_rotate, string_array_rotate, no_string_array_rotate);
    tristate!(string_array_shuffle, string_array_shuffle, no_string_array_shuffle);
    tristate!(
        string_array_wrappers_chained_calls,
        string_array_wrappers_chained_calls,
        no_string_array_wrappers_chained_calls
    );
    tristate!(transform_object_keys, transform_object_keys, no_transform_object_keys);
    tristate!(unicode_escape_sequence, unicode_escape_sequence, no_unicode_escape_sequence);

    if let Some(v) = cli.control_flow_flattening_threshold {
        opts.control_flow_flattening_threshold = v;
    }
    if let Some(v) = cli.dead_code_injection_threshold {
        opts.dead_code_injection_threshold = v;
    }
    if let Some(v) = cli.debug_protection_interval {
        opts.debug_protection_interval = v;
    }
    if let Some(v) = cli.split_strings_chunk_length {
        opts.split_strings_chunk_length = v;
    }
    if let Some(v) = cli.string_array_calls_transform_threshold {
        opts.string_array_calls_transform_threshold = v;
    }
    if let Some(v) = cli.string_array_threshold {
        opts.string_array_threshold = v;
    }
    if let Some(v) = cli.string_array_wrappers_count {
        opts.string_array_wrappers_count = v;
    }
    if let Some(v) = cli.string_array_wrappers_parameters_max_count {
        opts.string_array_wrappers_parameters_max_count = v;
    }
    if let Some(v) = cli.seed {
        opts.seed = v;
    }

    if let Some(v) = &cli.domain_lock_redirect_url {
        opts.domain_lock_redirect_url = v.clone();
    }
    if let Some(v) = &cli.identifiers_prefix {
        opts.identifiers_prefix = v.clone();
    }
    if let Some(v) = &cli.source_map_base_url {
        opts.source_map_base_url = v.clone();
    }
    if let Some(v) = &cli.source_map_file_name {
        opts.source_map_file_name = v.clone();
    }

    if let Some(v) = &cli.domain_lock {
        opts.domain_lock = v.clone();
    }
    if let Some(v) = &cli.force_transform_strings {
        opts.force_transform_strings = v.clone();
    }
    if let Some(v) = &cli.identifiers_dictionary {
        opts.identifiers_dictionary = v.clone();
    }
    if let Some(v) = &cli.reserved_names {
        opts.reserved_names = v.clone();
    }
    if let Some(v) = &cli.reserved_strings {
        opts.reserved_strings = v.clone();
    }
    if let Some(v) = &cli.string_array_encoding {
        opts.string_array_encoding = v.iter().copied().map(Into::into).collect();
    }
    if let Some(v) = &cli.string_array_indexes_type {
        opts.string_array_indexes_type = v.iter().copied().map(Into::into).collect();
    }

    if let Some(v) = cli.identifier_names_generator {
        opts.identifier_names_generator = v.into();
    }
    if let Some(v) = cli.options_preset {
        opts.options_preset = v.into();
    }
    if let Some(v) = cli.rename_properties_mode {
        opts.rename_properties_mode = v.into();
    }
    if let Some(v) = cli.source_map_mode {
        opts.source_map_mode = v.into();
    }
    if let Some(v) = cli.source_map_sources_mode {
        opts.source_map_sources_mode = v.into();
    }
    if let Some(v) = cli.string_array_wrappers_type {
        opts.string_array_wrappers_type = v.into();
    }
    if let Some(v) = cli.target {
        opts.target = v.into();
    }
}

/// Load an identifier-names cache from disk. Missing or empty file is OK.
fn load_identifier_cache(path: &Path) -> Result<Option<serde_json::Value>> {
    if !path.exists() {
        return Ok(None);
    }
    let raw = fs::read_to_string(path).with_context(|| format!("read cache {}", path.display()))?;
    if raw.trim().is_empty() {
        return Ok(None);
    }
    let v: serde_json::Value =
        serde_json::from_str(&raw).with_context(|| format!("parse cache {}", path.display()))?;
    Ok(Some(v))
}

/// Default output path for a single-file input.
fn default_output_for(input: &Path) -> PathBuf {
    let stem = input.file_stem().unwrap_or_else(|| OsStr::new("out"));
    let parent = input.parent().unwrap_or_else(|| Path::new("."));
    let mut name = stem.to_os_string();
    name.push("-obfuscated.js");
    parent.join(name)
}

fn read_input(path: &Path) -> Result<String> {
    if path.as_os_str() == OsStr::new("-") {
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s).context("read stdin")?;
        return Ok(s);
    }
    fs::read_to_string(path).with_context(|| format!("read {}", path.display()))
}

fn write_output(out_path: &Path, code: &str) -> Result<()> {
    if out_path.as_os_str() == OsStr::new("-") {
        std::io::stdout().write_all(code.as_bytes()).context("write stdout")?;
        return Ok(());
    }
    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            fs::create_dir_all(parent)
                .with_context(|| format!("create dir {}", parent.display()))?;
        }
    }
    fs::write(out_path, code).with_context(|| format!("write {}", out_path.display()))
}

/// Returns `true` if any glob pattern matches the given path.
fn excluded(path: &Path, patterns: &[Pattern]) -> bool {
    let s = path.to_string_lossy();
    patterns.iter().any(|p| p.matches(&s))
}

fn run_one(
    input: &Path,
    out: &Path,
    options: &ObfuscatorOptions,
) -> Result<Option<serde_json::Value>> {
    let src = read_input(input)?;
    let result = obfuscate(&src, options.clone())
        .map_err(|e| anyhow!("obfuscation failed for {}: {e}", input.display()))?;
    write_output(out, &result.code)?;

    // Source-map sidecar for `separate` mode (inline is embedded by the core lib).
    if options.source_map
        && matches!(options.source_map_mode, SourceMapMode::Separate)
        && out.as_os_str() != OsStr::new("-")
    {
        if let Some(map) = &result.source_map {
            let mut map_path = out.as_os_str().to_os_string();
            map_path.push(".map");
            let map_path = PathBuf::from(map_path);
            fs::write(&map_path, map).with_context(|| format!("write {}", map_path.display()))?;
        }
    }
    Ok(Some(result.identifier_names_cache))
}

/// Merge a per-file cache update into the aggregate. Objects merge key-wise; otherwise replace.
fn merge_cache(aggregate: &mut Option<serde_json::Value>, next: Option<serde_json::Value>) {
    let Some(next) = next else { return };
    match (aggregate.as_mut(), next) {
        (Some(serde_json::Value::Object(dst)), serde_json::Value::Object(src)) => {
            for (k, v) in src {
                dst.insert(k, v);
            }
        }
        (_, next) => {
            *aggregate = Some(next);
        }
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // 1. Load base options from --config (if provided).
    let mut options: ObfuscatorOptions = if let Some(p) = &cli.config {
        let raw = fs::read_to_string(p).with_context(|| format!("read config {}", p.display()))?;
        serde_json::from_str(&raw).with_context(|| format!("parse config {}", p.display()))?
    } else {
        ObfuscatorOptions::default()
    };

    // 2. Apply CLI overrides on top.
    apply_overrides(&mut options, &cli);

    // 3. Load identifier-names cache (if any) and merge into options.
    if let Some(cache_path) = &cli.identifier_names_cache_path {
        if let Some(v) = load_identifier_cache(cache_path)? {
            options.identifier_names_cache = Some(v);
        }
    }

    // 4. Decide single-file vs directory mode.
    let input = cli.input.clone();
    let is_stdin = input.as_os_str() == OsStr::new("-");

    let exclude_patterns: Vec<Pattern> = cli
        .exclude
        .clone()
        .unwrap_or_default()
        .iter()
        .map(|p| Pattern::new(p).with_context(|| format!("invalid --exclude glob: {p}")))
        .collect::<Result<_>>()?;

    let mut final_cache: Option<serde_json::Value> = options.identifier_names_cache.clone();

    if !is_stdin && input.is_dir() {
        // Directory mode: walk, mirror to --output.
        let out_root = cli
            .output
            .clone()
            .ok_or_else(|| anyhow!("--output is required when <input> is a directory"))?;
        if out_root.exists() && !out_root.is_dir() {
            bail!("--output must be a directory when <input> is a directory");
        }
        fs::create_dir_all(&out_root).with_context(|| format!("create {}", out_root.display()))?;

        // Sort for deterministic ordering.
        let mut entries: Vec<_> = WalkDir::new(&input)
            .into_iter()
            .filter_map(std::result::Result::ok)
            .filter(|e| e.file_type().is_file())
            .filter(|e| e.path().extension().and_then(OsStr::to_str) == Some("js"))
            .collect();
        entries.sort_by(|a, b| a.path().cmp(b.path()));

        // Build the filtered work list (post-exclude).
        let work: Vec<PathBuf> = entries
            .into_iter()
            .map(|e| e.into_path())
            .filter(|p| !excluded(p, &exclude_patterns))
            .collect();

        if work.is_empty() {
            eprintln!("warning: no .js files found under {}", input.display());
        } else if cli.identifier_names_cache_path.is_some() {
            // Cache strategy (b): when a cross-file identifier-names cache path is
            // configured we keep this loop sequential so each file sees the
            // accumulated cache from prior files. This preserves stable renames
            // across the tree.
            for p in &work {
                let rel = p.strip_prefix(&input).unwrap_or(p);
                let dest = out_root.join(rel);
                let mut per_file = options.clone();
                per_file.identifier_names_cache.clone_from(&final_cache);
                let updated = run_one(p, &dest, &per_file)?;
                merge_cache(&mut final_cache, updated);
                if options.log {
                    eprintln!("obfuscated {}", p.display());
                }
            }
        } else {
            // Parallel path: no cross-file cache requested. Each file gets its own
            // clone of `options` (deterministic per (source, options, seed)) and
            // runs on the rayon thread pool. Errors are collected and the first
            // one is surfaced; per-file caches are merged after the parallel pass.
            let log = options.log;
            let updates: Vec<Result<Option<serde_json::Value>>> = work
                .par_iter()
                .map(|p| {
                    let rel = p.strip_prefix(&input).unwrap_or(p);
                    let dest = out_root.join(rel);
                    let per_file = options.clone();
                    let res = run_one(p, &dest, &per_file);
                    if log && res.is_ok() {
                        eprintln!("obfuscated {}", p.display());
                    }
                    res
                })
                .collect();
            for update in updates {
                let updated = update?;
                merge_cache(&mut final_cache, updated);
            }
        }
    } else {
        // Single-file or stdin mode.
        let out_path_initial = cli.output.clone().unwrap_or_else(|| {
            if is_stdin {
                PathBuf::from("-")
            } else {
                default_output_for(&input)
            }
        });
        // If --output is an existing directory, place the file under it.
        let out_path = if !is_stdin && out_path_initial.is_dir() {
            out_path_initial.join(
                input.file_name().map(PathBuf::from).unwrap_or_else(|| PathBuf::from("output.js")),
            )
        } else {
            out_path_initial
        };
        let updated = run_one(&input, &out_path, &options)?;
        merge_cache(&mut final_cache, updated);
        if options.log && out_path.as_os_str() != OsStr::new("-") {
            eprintln!("wrote {}", out_path.display());
        }
    }

    // 5. Persist the identifier-names cache back to disk, if a path was given.
    if let Some(cache_path) = &cli.identifier_names_cache_path {
        let payload = final_cache.unwrap_or_else(|| serde_json::Value::Object(Default::default()));
        let serialized =
            serde_json::to_string_pretty(&payload).context("serialize identifier cache")?;
        if let Some(parent) = cache_path.parent() {
            if !parent.as_os_str().is_empty() && !parent.exists() {
                fs::create_dir_all(parent)
                    .with_context(|| format!("create dir {}", parent.display()))?;
            }
        }
        fs::write(cache_path, serialized)
            .with_context(|| format!("write cache {}", cache_path.display()))?;
    }

    Ok(())
}
