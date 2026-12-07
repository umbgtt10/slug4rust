# ADR-CountsNeverTime

## Status

- **Status:** Accepted
- **Date:** 2026-12-07

## Context

A tool that holds a codebase to speed could time it: wall-clock duration, CPU time, a benchmark's median.

## Decision

slug4rust measures **instructions executed**, never time: not as a figure, not in the report, not as an advisory
column.

## Forcing constraints / Evidence

The owner's decision for stingy4rust (its ADR-TimeIsNotMeasured, 2026-11-21) and again for this tool, 2026-12-07: a
duration differs between the owner's two laptops on one commit, between two runs on one, and with whatever else the
machine is doing, and a figure that moves with nothing changed is read as a change. A count of instructions under a
fixed virtual CPU does not move.

## Rejected alternatives

- **A timed benchmark with statistics**: useful to a person on an idle machine, flaky as a gate.
- **A non-gating timing column**: misleading in every comparison between two runs.

## Consequences

What a CPU makes of the instructions -- cache misses, mispredicted branches, stalls -- is not seen. An instruction
budget catches added work, not slower work of the same size. The design's open question 1 is whether Callgrind's
simulated cache and branch figures earn a budget beside it.
