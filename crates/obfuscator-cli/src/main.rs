//! CLI entry point. Phase 0 scaffold — flags will be expanded to upstream parity in Phase 3.

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;
use obfuscator_core::{obfuscate, ObfuscatorOptions};

#[derive(Debug, Parser)]
#[command(name = "obfuscator-cli", version, about = "Rust port of javascript-obfuscator")]
struct Cli {
    /// Input JavaScript file (or `-` for stdin).
    input: PathBuf,

    /// Output file. Defaults to `<input>.obfuscated.js`.
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Path to a JSON options file (upstream-compatible format).
    #[arg(long)]
    config: Option<PathBuf>,

    /// Override seed. Same semantics as upstream.
    #[arg(long)]
    seed: Option<i64>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let source = if cli.input.to_string_lossy() == "-" {
        use std::io::Read;
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s).context("read stdin")?;
        s
    } else {
        fs::read_to_string(&cli.input).with_context(|| format!("read {}", cli.input.display()))?
    };

    let mut options: ObfuscatorOptions = match &cli.config {
        Some(p) => {
            let raw = fs::read_to_string(p).with_context(|| format!("read {}", p.display()))?;
            serde_json::from_str(&raw).context("parse config JSON")?
        }
        None => ObfuscatorOptions::default(),
    };
    if let Some(s) = cli.seed {
        options.seed = s;
    }

    let out = obfuscate(&source, options).context("obfuscation failed")?;

    let dest = cli.output.unwrap_or_else(|| {
        let mut p = cli.input.clone();
        let stem = p.file_stem().map_or_else(|| "out".into(), std::ffi::OsStr::to_os_string);
        p.set_file_name(format!("{}.obfuscated.js", stem.to_string_lossy()));
        p
    });
    fs::write(&dest, &out.code).with_context(|| format!("write {}", dest.display()))?;
    eprintln!("wrote {}", dest.display());
    Ok(())
}
