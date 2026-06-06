//! Identifier-renaming transform — port of upstream's `ScopeIdentifiersTransformer`
//! (and related `RenameIdentifierTransformer`).
//!
//! Upstream source: `node-transformers/rename-identifiers-transformers/`
//!
//! For every binding in a non-root scope (and optionally root if `renameGlobals` is set),
//! generates a new name via the configured `identifierNamesGenerator` and rewrites every
//! reference to that binding accordingly. Property names are NEVER renamed by this
//! transform — that's `rename-properties`'s job and is gated by `renameProperties`.
//!
//! Options consumed:
//! * `identifierNamesGenerator` (hexadecimal / mangled / mangled-shuffled / dictionary)
//! * `renameGlobals`
//! * `reservedNames` (regex list — exact-name matches in v1; regex support arrives with
//!   the `renameProperties` transform)
//! * `identifiersDictionary`
//! * `identifiersPrefix`
//! * `identifierNamesCache` (round-trippable; written into `ctx.identifier_cache`)
//!
//! Determinism: hex / mangled-shuffled draws from `ctx.rng`; mangled is deterministic
//! by index; dictionary cycles through the provided words.
//!
//! Implementation strategy: build `Semantic` once to enumerate symbols, build a
//! `SymbolId -> new_name` map plus a parallel `ReferenceId -> new_name` map, then drop
//! `Semantic` (its borrow blocks AST mutation). Walk the AST with `VisitMut` and rewrite
//! every `BindingIdentifier`/`IdentifierReference` whose stored ID is in the maps. The
//! IDs were planted into `Cell`s by `SemanticBuilder` and survive the borrow drop.

use std::cell::RefCell;

use oxc_allocator::Allocator;
use oxc_ast::ast::{BindingIdentifier, IdentifierReference, Program};
use oxc_ast::AstBuilder;
use oxc_ast_visit::VisitMut;
use oxc_syntax::scope::ScopeFlags;
use rand::Rng;
use rand_chacha::ChaCha20Rng;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::context::ObfuscationContext;
use crate::error::Result;
use crate::options::IdentifierNamesGenerator;
use crate::semantic;
use crate::transforms::TransformStage;

#[derive(Debug)]
pub struct RenameIdentifiersTransform;

impl TransformStage for RenameIdentifiersTransform {
    fn name(&self) -> &'static str {
        "rename-identifiers"
    }

    fn apply<'a>(
        &self,
        allocator: &'a Allocator,
        program: &mut Program<'a>,
        ctx: &mut ObfuscationContext,
    ) -> Result<()> {
        // Build a SymbolId -> new_name map; collect each reference's new_name keyed by
        // ReferenceId (so we can read it back without holding the Semantic borrow).
        let plan = build_plan(ctx, program)?;
        if plan.symbol_renames.is_empty() {
            return Ok(());
        }
        // Persist into the cross-run identifier cache (mirror upstream's
        // identifierNamesCache shape: { "originalName": "newName", ... } — best-effort).
        for (orig, new) in &plan.cache_pairs {
            ctx.identifier_cache.insert(orig.clone(), new.clone());
        }
        let mut renamer = Renamer { builder: AstBuilder::new(allocator), plan: &plan };
        renamer.visit_program(program);
        Ok(())
    }
}

#[derive(Default)]
struct Plan {
    /// Map from `SymbolId.index()` to new name (for `BindingIdentifier`).
    symbol_renames: FxHashMap<u32, String>,
    /// Map from `ReferenceId.index()` to new name (for `IdentifierReference`).
    /// Pre-computed at plan-build time by resolving each reference to its symbol while
    /// `Semantic` is still alive.
    reference_renames: FxHashMap<u32, String>,
    cache_pairs: Vec<(String, String)>,
}

fn build_plan(ctx: &mut ObfuscationContext, program: &Program<'_>) -> Result<Plan> {
    let (semantic, _diag) = semantic::build(program)?;
    let scoping = semantic.scoping();

    let reserved: FxHashSet<String> = ctx.options.reserved_names.iter().cloned().collect();
    let mut plan = Plan::default();
    let mut generator = NameGenerator::new(
        ctx.options.identifier_names_generator,
        &ctx.options.identifiers_prefix,
        ctx.options.identifiers_dictionary.clone(),
        // Lift the seeded RNG out of ctx; we'll restore it after.
        RefCell::new(std::mem::replace(
            &mut ctx.rng,
            rand_chacha::rand_core::SeedableRng::seed_from_u64(0),
        )),
    );

    let rename_globals = ctx.options.rename_globals;
    let root_scope = oxc_syntax::scope::ScopeId::new(0);

    // Iterate scopes in deterministic order (descendants-from-root). For each scope's
    // bindings, generate a fresh name unless the symbol is in a global scope we're
    // skipping or its original name is reserved.
    for scope_id in scoping.scope_descendants_from_root() {
        let is_global_scope =
            scope_id == root_scope || scoping.scope_flags(scope_id).contains(ScopeFlags::Top);
        if is_global_scope && !rename_globals {
            continue;
        }
        let bindings = scoping.get_bindings(scope_id);
        for (orig_name, symbol_id) in bindings {
            let orig = orig_name.to_string();
            if reserved.contains(&orig) {
                continue;
            }
            // Skip if already renamed (could happen with redeclarations).
            let idx = symbol_id.index() as u32;
            if plan.symbol_renames.contains_key(&idx) {
                continue;
            }
            // Consult identifierNamesCache first — if this original name was renamed in a
            // previous build, reuse the same new name for cross-build consistency.
            let new_name = if let Some(cached) = ctx.identifier_cache.get(&orig) {
                cached.clone()
            } else {
                generator.next(&orig, &plan.symbol_renames)
            };
            plan.cache_pairs.push((orig, new_name.clone()));
            plan.symbol_renames.insert(idx, new_name);
        }
    }

    // Build reference_id -> new_name by walking each symbol's resolved references.
    for symbol_id in scoping.symbol_ids() {
        let key = symbol_id.index() as u32;
        let Some(new_name) = plan.symbol_renames.get(&key) else { continue };
        for ref_id in scoping.get_resolved_reference_ids(symbol_id) {
            plan.reference_renames.insert(ref_id.index() as u32, new_name.clone());
        }
    }

    // Restore the RNG.
    ctx.rng = generator.into_rng();
    Ok(plan)
}

struct NameGenerator {
    kind: IdentifierNamesGenerator,
    prefix: String,
    dictionary: Vec<String>,
    dict_idx: usize,
    /// Counter for deterministic generators (mangled).
    counter: u64,
    /// RNG borrowed from the obfuscation context. Restored on `into_rng`.
    rng: RefCell<ChaCha20Rng>,
}

impl NameGenerator {
    fn new(
        kind: IdentifierNamesGenerator,
        prefix: &str,
        dictionary: Vec<String>,
        rng: RefCell<ChaCha20Rng>,
    ) -> Self {
        Self { kind, prefix: prefix.to_owned(), dictionary, dict_idx: 0, counter: 0, rng }
    }

    fn into_rng(self) -> ChaCha20Rng {
        self.rng.into_inner()
    }

    fn next(&mut self, _orig: &str, taken: &FxHashMap<u32, String>) -> String {
        loop {
            let candidate = match self.kind {
                IdentifierNamesGenerator::Hexadecimal => self.next_hex(),
                IdentifierNamesGenerator::Mangled => self.next_mangled(),
                IdentifierNamesGenerator::MangledShuffled => self.next_mangled_shuffled(),
                IdentifierNamesGenerator::Dictionary => self.next_dictionary(),
            };
            let final_name = if self.prefix.is_empty() {
                candidate
            } else {
                format!("{}_{}", self.prefix, candidate)
            };
            // Cheap collision check against already-issued names.
            if !taken.values().any(|n| *n == final_name) {
                return final_name;
            }
        }
    }

    fn next_hex(&mut self) -> String {
        // Upstream uses `_0x` followed by 4-7 hex digits drawn from RNG. We mirror.
        let digits = self.rng.borrow_mut().gen_range(4..=7);
        let max: u64 = 16u64.saturating_pow(digits);
        let v: u64 = self.rng.borrow_mut().gen_range(0..max);
        format!("_0x{v:0width$x}", width = digits as usize)
    }

    fn next_mangled(&mut self) -> String {
        let n = self.counter;
        self.counter += 1;
        Self::index_to_mangled(n)
    }

    fn next_mangled_shuffled(&mut self) -> String {
        // Shuffle the index space by XOR with a per-session salt drawn once.
        let salt: u64 = self.rng.borrow_mut().gen();
        let n = self.counter ^ salt;
        self.counter += 1;
        Self::index_to_mangled(n)
    }

    fn next_dictionary(&mut self) -> String {
        if self.dictionary.is_empty() {
            // Fallback to mangled when no dictionary configured.
            return self.next_mangled();
        }
        let w = &self.dictionary[self.dict_idx % self.dictionary.len()];
        self.dict_idx += 1;
        w.clone()
    }

    /// Map index `n` to a mangled identifier: `a, b, ..., z, A, ..., Z, aa, ab, ...`.
    /// Matches upstream's `MangledIdentifierNamesGenerator` alphabet.
    fn index_to_mangled(mut n: u64) -> String {
        const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
        let base = ALPHABET.len() as u64;
        let mut buf = Vec::new();
        loop {
            buf.push(ALPHABET[(n % base) as usize]);
            n /= base;
            if n == 0 {
                break;
            }
            n -= 1;
        }
        buf.reverse();
        String::from_utf8(buf).unwrap_or_else(|_| String::from("_"))
    }
}

struct Renamer<'a, 'p> {
    builder: AstBuilder<'a>,
    plan: &'p Plan,
}

impl<'a> VisitMut<'a> for Renamer<'a, '_> {
    fn visit_binding_identifier(&mut self, it: &mut BindingIdentifier<'a>) {
        let Some(sid) = it.symbol_id.get() else { return };
        if let Some(new_name) = self.plan.symbol_renames.get(&(sid.index() as u32)) {
            it.name = self.builder.ident(new_name);
        }
    }

    fn visit_identifier_reference(&mut self, it: &mut IdentifierReference<'a>) {
        let Some(rid) = it.reference_id.get() else { return };
        if let Some(new_name) = self.plan.reference_renames.get(&(rid.index() as u32)) {
            it.name = self.builder.ident(new_name);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mangled_alphabet_first_terms() {
        assert_eq!(NameGenerator::index_to_mangled(0), "a");
        assert_eq!(NameGenerator::index_to_mangled(25), "z");
        assert_eq!(NameGenerator::index_to_mangled(26), "A");
        assert_eq!(NameGenerator::index_to_mangled(51), "Z");
        // After Z the next term is `aa` (mirrors upstream's base-52 with a -1 carry).
        assert_eq!(NameGenerator::index_to_mangled(52), "aa");
    }
}
