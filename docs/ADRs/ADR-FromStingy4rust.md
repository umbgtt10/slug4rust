# ADR-FromStingy4rust

## Status

- **Status:** Accepted
- **Date:** 2026-12-07

## Context

stingy4rust settled, between 2026-11-20 and 2026-11-22, how a *4rust budget tool is shaped. slug4rust is its sibling
for instructions.

## Decision

These of stingy4rust's decisions hold here as they are written there, and are not restated:

- **ADR-ProfilesArePlainFunctions**: profiles are plain functions with a name and a seed, in a static registry; no macro.
- **ADR-TheProfileTargetIsATestWithoutHarness**: a project's profiles live in a test target with `harness = false`,
  here named `slug`.
- **ADR-OneThreadWhileMeasuring**: a profile runs on one thread.
- **ADR-OneBudgetFileAtTheRoot**: one budget file at the workspace root, here `slug4rust-budget.json`.
- **ADR-ToleranceIsZeroAndPerFigure**: zero tolerance unless a figure is given one.
- **ADR-FiguresAreFlatPaths**: figures are dot-joined paths; a `.` in a name is refused.
- **ADR-ExitCodesSeparateVerdictFromFailure**: 0 within, 1 a failing verdict, 2 unable to measure.
- **ADR-TechnologyFreeSafeCore**: the core is `no_std`, technology-free and forbids `unsafe`.

## Forcing constraints / Evidence

The owner's agreement of 2026-12-07 that slug4rust is stingy4rust's sibling; the decisions were the owner's, in
stingy4rust's design, and nothing about counting instructions in place of bytes changes their reasons.

## Consequences

A project that runs both tools writes its profiles once, with two thin `main`s, and reads two budgets of one shape.
