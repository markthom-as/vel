# 064 - iOS Project Chip Orange Cleanup

## Status

Complete

## Problem

The iOS Now task project chip color palette includes Vel orange, which allows passive metadata such as the `personal` project tag to look like an active interface state.

## Scope

- Remove Vel orange from the project chip color palette.
- Keep project chips visually scannable with non-orange system accents.
- Preserve Vel orange for active, selected, recording, and submit-ready interface states.

## Verification

- Confirm the changed SwiftUI source compiles.
- Confirm the scoped diff does not introduce whitespace errors.
