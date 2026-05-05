# 069 - Rust Toolchain 1.90

## Status

Complete

## Problem

The repo was pinned to Rust 1.86.0, but the current dependency set requires Rust 1.88 or newer. Plain `cargo` commands failed in the Vel repo even though newer local toolchains were installed.

## Scope

- Update the Vel repo Rust toolchain pin to an installed compiler version that satisfies current dependencies.
- Do not change dependency versions or workspace code.

## Verification Results

- `rustc --version`
- `cargo --version`
- `cargo fmt --check`
- `cargo test -p veld get_now_without_current_context_projects_local_commitments --lib -- --nocapture`
- `cargo test -p veld daily_loop_inputs_include_due_local_commitments --lib -- --nocapture`
