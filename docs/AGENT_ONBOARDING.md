# Agent onboarding

Companion to `.agents/PRIMER.md`. Walk-through for a fresh agent. Total time: ~5 min.

## Minute 1 — Read the primer

Read `.agents/PRIMER.md` end-to-end. It has the locked decisions, glossary, repo map, and upstream source pointers. Don't skim.

## Minute 2 — Verify the toolchain

```bash
cargo --version       # 1.96+
rustc --version       # 1.96+
node --version        # 20+
```

If `cargo` isn't on PATH: `source ~/.cargo/env` (or fish: `source ~/.cargo/env.fish`).

## Minute 3 — Build & test the baseline

```bash
cargo build --workspace
cargo test --workspace
```

Both should pass. If `cargo test --test parity` fails, the parity harness needs npm install:

```bash
cd tools/parity-harness && npm install && cd ../..
```

## Minute 4 — Read the architecture

Read `docs/ARCHITECTURE.md`. Focus on:
- Pipeline ordering (why transforms run in a specific sequence).
- The `TransformStage` trait contract.
- The `ObfuscationContext` shared state.

## Minute 5 — Pick a task

Read `docs/TASKS.md`. It's organized by phase. Within Phase 2, transforms are independent — pick any unclaimed one. Claim by editing the task row with your agent name.

Then follow `.agents/skills/add-transform.md`.

---

## When you get stuck

| Problem | First thing to check |
|---|---|
| Test fails with parse error | Source file has syntax our parser doesn't yet accept. Open an issue or pin the test. |
| Parity test diff | `.agents/skills/verify-parity.md` |
| `cargo test --test parity` "no such test" | `tools/parity-harness/` not installed. `cd` in and `npm install`. |
| oxc API confusion | https://docs.rs/oxc/0.134.0/ |
| Don't understand what an option does | `docs/TRANSFORMS.md` cross-references each option to upstream source. |
| Don't understand WHY a decision was made | `.agents/PRIMER.md#locked-decisions` |
