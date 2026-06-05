# .agents/

AI-agent harness for `rust-javascript-obfuscator`. Lets future agents prime their context fast and work in parallel without conflicts.

## Read order

1. **`PRIMER.md`** — 5-minute onboarding. Always read first.
2. **`../docs/AGENT_ONBOARDING.md`** — longer-form companion to PRIMER.
3. **Topic-specific:**
   - `skills/add-transform.md` — implementing a new transform.
   - `skills/verify-parity.md` — debugging parity diff failures.
   - `skills/bench-transform.md` — writing benchmarks.
4. **Spawn subagents** from `agents/*.md` for parallel work.

## Files

```
PRIMER.md                        Onboarding. READ FIRST.
README.md                        This file.
skills/
  add-transform.md               TDD recipe for adding a transform.
  verify-parity.md               Debug recipe for parity diff failures.
  bench-transform.md             criterion bench recipe.
agents/
  transform-implementer.md       Subagent: implements one transform end-to-end.
  parity-investigator.md         Subagent: investigates and fixes parity failures.
  perf-optimizer.md              Subagent: profiles + optimizes a transform.
```

## Maintenance

If you (an agent) discover something a future agent would benefit from knowing — a non-obvious gotcha, an upstream quirk, a recipe — update the relevant skill or PRIMER. The harness is a living document.
