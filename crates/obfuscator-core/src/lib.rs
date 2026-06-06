#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]
//! `obfuscator-core` — Rust port of [javascript-obfuscator].
//!
//! Public entry point: [`obfuscate`].
//!
//! [javascript-obfuscator]: https://github.com/javascript-obfuscator/javascript-obfuscator

pub mod context;
pub mod error;
pub mod options;
pub mod pipeline;
pub mod semantic;
pub mod transforms;
pub mod unicode_escape;

pub use crate::error::{ObfuscationError, Result};
pub use crate::options::ObfuscatorOptions;
pub use crate::pipeline::{obfuscate, ObfuscationOutput};
