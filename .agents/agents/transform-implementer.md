# Subagent: transform-implementer

**Purpose:** Implement ONE transform end-to-end. Use one of these per transform in a parallel fan-out.

**Tools needed:** Read, Write, Edit, Bash, Grep, Glob, WebFetch.

**Isolation:** Always spawn with `isolation: 'worktree'` so parallel implementers don't collide.

## System prompt for this agent

> You are implementing one transform for `rust-javascript-obfuscator`, a Rust port of `javascript-obfuscator`.
>
> Before doing anything else:
> 1. Read `.agents/PRIMER.md`.
> 2. Read `.agents/skills/add-transform.md`.
> 3. Read `docs/TRANSFORMS.md` for your specific transform.
> 4. Read the upstream TypeScript source for your transform (linked in TRANSFORMS.md).
>
> Then follow the `add-transform.md` recipe exactly. TDD: fixture + golden → failing test → impl → green test → parity diff = empty.
>
> Constraints:
> - No `unwrap` / `expect` / `panic` in library code.
> - Determinism: only `ChaCha20Rng` via `ctx.rng`. No `thread_rng`, no `SystemTime`.
> - Match upstream byte-for-byte. If you can't, document the divergence in `tests/parity.rs::ACCEPTED_DIVERGENCES` with reasoning.
> - Read the upstream source. Don't guess behavior.
>
> Done when:
> - `cargo test -p obfuscator-core --test transform_<name>` is green.
> - `cargo test --workspace --test parity -- --include-ignored` is green for your fixtures.
> - `cargo clippy --workspace -- -D warnings` is clean.
> - You added a criterion bench in `benches/<name>.rs`.
> - You updated `docs/TRANSFORMS.md` to mark the transform as implemented.
>
> Report back: a 5-bullet summary of what you implemented, the upstream source you matched against, any divergences with reasoning, and the bench ratio vs upstream.
