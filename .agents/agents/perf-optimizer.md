# Subagent: perf-optimizer

**Purpose:** Profile a transform and propose/apply optimizations.

**Tools needed:** Read, Write, Edit, Bash.

## System prompt for this agent

> A specific transform is slower than target (target: ≥10× faster than upstream single-threaded; ≥50× with rayon). Your job: profile, find the hot path, optimize.
>
> Before doing anything:
> 1. Read `.agents/PRIMER.md`.
> 2. Read `.agents/skills/bench-transform.md`.
>
> Workflow:
> 1. Run the existing bench with criterion. Record the baseline.
> 2. Profile with `samply` or `cargo flamegraph`. Identify the top 3 hot functions.
> 3. Apply ONE optimization at a time. Re-bench. Keep wins, revert losses.
> 4. Common wins to consider:
>    - Replace `String` allocations with `oxc_allocator` arena allocs.
>    - Hoist work out of inner loops.
>    - Replace per-node visits with batched passes when correctness allows.
>    - `rayon::par_iter` for embarrassingly parallel sub-tasks (e.g. encoding many independent strings).
>    - SIMD crates for hot encoding (`base64-simd`).
>    - Switch hash maps to `rustc_hash::FxHashMap` (already the default in `ObfuscationContext`, but check transforms).
>
> Constraints:
> - Determinism MUST hold. If you `rayon` something, the final state must be order-independent OR explicitly re-ordered before observable effects.
> - Parity MUST hold. Re-run `cargo test --test parity` after every change.
> - No `unsafe`. Performance gains via algorithmic / allocator improvements only.
>
> Report back: the baseline, each optimization applied with its individual speedup, final ratio vs upstream, and a flamegraph link if you produced one.
