//! Shared mutable state passed through every transform: seeded RNG, identifier cache,
//! string array builder, reserved-name set.
//!
//! Determinism contract: given the same `(source, options)`, the obfuscator MUST produce
//! the same output. Achieved by:
//! - Using only [`rand_chacha::ChaCha20Rng`] (never `thread_rng`).
//! - Seeding from `options.seed` deterministically; seed `0` is treated specially upstream
//!   (random per run); we mirror that by deriving a stable seed from the input hash.

use rand_chacha::rand_core::SeedableRng;
use rand_chacha::ChaCha20Rng;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::options::ObfuscatorOptions;

/// Per-obfuscation context. One instance lives for the duration of a single `obfuscate` call.
pub struct ObfuscationContext {
    pub options: ObfuscatorOptions,
    pub rng: ChaCha20Rng,
    /// Map from original identifier name → obfuscated name. Persisted across runs if the
    /// user supplies `identifierNamesCache`.
    pub identifier_cache: FxHashMap<String, String>,
    /// Reserved names that must never be renamed.
    pub reserved_names: FxHashSet<String>,
}

impl std::fmt::Debug for ObfuscationContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ObfuscationContext")
            .field("options", &self.options)
            .field("identifier_cache_len", &self.identifier_cache.len())
            .field("reserved_names_len", &self.reserved_names.len())
            .finish_non_exhaustive()
    }
}

impl ObfuscationContext {
    pub fn new(options: ObfuscatorOptions, source: &str) -> Self {
        let seed = derive_seed(options.seed, source);
        let rng = ChaCha20Rng::seed_from_u64(seed);
        let reserved_names: FxHashSet<String> = options.reserved_names.iter().cloned().collect();
        // Seed the identifier cache from `identifierNamesCache` so a binding that was
        // renamed in a previous build keeps the same new name in this build. The cache
        // shape mirrors upstream's: `{"originalName": "obfuscatedName", ...}`.
        let mut identifier_cache: FxHashMap<String, String> = FxHashMap::default();
        if let Some(serde_json::Value::Object(map)) = &options.identifier_names_cache {
            for (k, v) in map {
                if let Some(s) = v.as_str() {
                    identifier_cache.insert(k.clone(), s.to_string());
                }
            }
        }
        Self { options, rng, identifier_cache, reserved_names }
    }
}

/// Derive a stable u64 seed.
///
/// Upstream behavior: `seed === 0` → random per run. We instead derive from the input hash
/// so reruns are reproducible (parity tests pin both sides to a non-zero seed; this path is
/// only exercised when callers explicitly pass 0 and we still want determinism).
fn derive_seed(seed: i64, source: &str) -> u64 {
    if seed != 0 {
        return seed as u64;
    }
    // FxHasher is deterministic across runs and platforms.
    use std::hash::{BuildHasher, Hasher};
    let mut h = rustc_hash::FxBuildHasher.build_hasher();
    h.write(source.as_bytes());
    h.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::RngCore;

    #[test]
    fn same_seed_same_rng_stream() {
        let mut a =
            ObfuscationContext::new(ObfuscatorOptions { seed: 42, ..Default::default() }, "x");
        let mut b =
            ObfuscationContext::new(ObfuscatorOptions { seed: 42, ..Default::default() }, "x");
        assert_eq!(a.rng.next_u64(), b.rng.next_u64());
    }

    #[test]
    fn seed_zero_derives_from_source() {
        let a = ObfuscationContext::new(ObfuscatorOptions::default(), "let a = 1;");
        let b = ObfuscationContext::new(ObfuscatorOptions::default(), "let a = 1;");
        let c = ObfuscationContext::new(ObfuscatorOptions::default(), "let b = 2;");
        let (a_seed, b_seed, c_seed) = (
            derive_seed(0, "let a = 1;"),
            derive_seed(0, "let a = 1;"),
            derive_seed(0, "let b = 2;"),
        );
        assert_eq!(a_seed, b_seed);
        assert_ne!(a_seed, c_seed);
        let _ = (a, b, c);
    }
}
