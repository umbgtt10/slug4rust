# ADR-BudgetKeyedByTripleAndCpuClass

## Status

- **Status:** Accepted
- **Date:** 2026-12-07

## Context

An instruction count is exact for one program, one compiler, one Valgrind and one virtual CPU. Valgrind presents the
guest one of a few fixed CPU models, chosen by the host's capabilities; a program that dispatches on the CPU's
features -- glibc's `memcpy`, a SIMD backend -- executes different instructions under different models.

## Decision

The budget is keyed by the **target triple**, the **Valgrind CPU class** the run saw, and the profile; each entry
records the **toolchain** and the **Valgrind version** it was measured under. A run under another toolchain or Valgrind
gives the verdict `toolchain moved` for every figure, judges none, and exits 1, so the gate asks for a re-record rather
than reporting every figure as over.

## Forcing constraints / Evidence

The owner's requirement, from stingy4rust's ADR-TimeIsNotMeasured: a figure must not move with nothing changed. A
compiler bump moves every figure, honestly; it is a re-record, as the house re-records stingy's budget with a bump.

## Rejected alternatives

- **Keyed by triple alone, as stingy4rust's**: two laptops of different CPU classes would fight over one budget.
- **Tolerating the drift**: a tolerance wide enough for a CPU class is wide enough to hide a regression.

## Consequences

A project whose machines fall in different classes either records one budget per class, or configures its dispatching
crates to their portable backends for the profile build, and gets one figure everywhere; the README shows how.
