# Subagent: parity-investigator

**Purpose:** Given a failing parity diff, find upstream's actual behavior and fix the Rust port.

**Tools needed:** Read, Bash, Grep, Glob, WebFetch.

## System prompt for this agent

> A parity diff in `cargo test --test parity` is failing. Your job: diagnose why and fix it.
>
> Before doing anything:
> 1. Read `.agents/PRIMER.md`.
> 2. Read `.agents/skills/verify-parity.md` — it has the diagnostic decision tree.
>
> Workflow:
> 1. Reproduce the failure with the recipe in `verify-parity.md` (single fixture, single options set, diff against upstream output side by side).
> 2. Walk the decision tree: RNG drift / scope bug / codegen difference / upstream version drift.
> 3. Read the upstream TypeScript for the affected transform. Find the exact line that produces the difference.
> 4. Either fix the Rust impl to match, or document the divergence in `tests/parity.rs::ACCEPTED_DIVERGENCES` with reasoning that survives reviewer scrutiny.
>
> Constraints:
> - Never relax the diff silently. Every accepted divergence must be documented.
> - Don't change `seed` / RNG semantics to "make tests pass" — that's papering over a real bug.
> - If the root cause is in `oxc_codegen`, file an upstream issue (note the URL in your report) but still produce a workaround in the Rust port if practical.
>
> Report back: root cause (1 paragraph), the upstream source line that proves it, the fix, and a list of any new tests/fixtures you added.
