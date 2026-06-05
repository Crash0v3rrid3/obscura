# Contributing

## Setup

```bash
git config core.hooksPath .githooks
cd tools/parity-harness && npm install && cd ../..
cargo build --workspace
```

## Workflow

1. Pick a task from `docs/TASKS.md` and claim it.
2. Branch: `git checkout -b <type>/<short-description>` (e.g. `feat/string-array`).
3. TDD: write the failing test, then the impl.
4. `cargo fmt && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`.
5. Commit using Conventional Commits (enforced by `.githooks/commit-msg`).
6. Open a PR; ensure all CI jobs are green.

## Branch protection (recommended)

- `main` is protected.
- Require PR + 1 review + green CI for merge.
- Squash-merge by default.
- Linear history.
- Required CI checks: `fmt`, `clippy`, `test`, `parity`, `audit`.

## Commit types

`feat fix docs style refactor perf test build ci chore revert` — see Conventional Commits 1.0.

Scope is optional but useful: `feat(string-array): ...`, `fix(rename-identifiers): ...`.

## Code review

- Reviewers verify parity tests still pass.
- For perf changes, reviewers verify benchmarks attached to the PR.
- For any new transform, the PR description includes the upstream TypeScript source it's matching.
