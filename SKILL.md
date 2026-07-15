---
name: pr-docs-loop
description: "Extended PR pipeline: Discover→Explore→Opportunity→Plan→work-with-pr for ast-grep docs."
type: workflow
author: loop-engineering
version: "1.0.0"
---

# PR Docs Loop

An extended Loop Engineering pipeline that generates a documentation PR for ast-grep core APIs.

## Goal

Add comprehensive rustdoc documentation to `crates/core/src` public APIs and deliver it as an atomic-commit PR.

## State

- `STATE.md` tracks phase completion and verification gates.
- Handoff files: `discover_output.yaml`, `exploration_results.yaml`, `opportunity_results.yaml`, `handoff_to_work_with_pr.yaml`.

## Guardrails

- No functional code changes.
- Atomic commits per logical file group.
- All `cargo doc`, `cargo clippy`, `cargo test` must pass before push.

## Verification

- L1: Loop artifact schema and state coverage.
- L3: Apply patch, run `cargo test -p ast-grep-core`.
