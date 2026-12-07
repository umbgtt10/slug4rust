# ADR-CallgrindIsTheCounter

## Status

- **Status:** Accepted
- **Date:** 2026-12-07

## Context

Three ways to count the instructions a run executes were weighed on 2026-12-07:

| counter | the same figure on two machines | needs | cost |
|---|---|---|---|
| Valgrind's Callgrind | yes, within a Valgrind CPU class | Valgrind installed; no privileges | 20 to 50 times slower |
| the CPU's counter (`perf_event_open`) | close, but glibc and other crates dispatch on the CPU's features | `perf_event_paranoid` of 2 or less: the owner's laptop has 4 | almost free |
| QEMU with an instruction-counting plugin | yes, under a fixed CPU model | a plugin built from QEMU's sources | slow |

## Decision

**Callgrind is the counter**, its `Ir` event, run by the subcommand over each profile in a process of its own. A
hardware-counter backend may come later, in `slug4rust-host`, as an option where a machine allows it, never as the
gate's default.

## Forcing constraints / Evidence

The owner's answer of 2026-12-07. Callgrind counts the instructions of Valgrind's virtual CPU, needs no privileges,
attributes them to functions with inclusive costs -- which is what scopes are built on -- and is a package install on
the house's Linux machines. The hardware counter is blocked on the owner's laptop without root, and differs between
CPUs where the program dispatches on them.

## Rejected alternatives

- **The hardware counter as the default**: privileges, and figures that differ between the two laptops.
- **QEMU first**: a plugin to build and ship, and no gain on the host over Callgrind; it remains the boards' candidate.

## Consequences

Valgrind is a requirement wherever the gate runs, checked first and named when missing. A profile runs 20 to 50 times
slower than natively: the house's profiles run in seconds, so a gate run takes about a minute. Windows and macOS, where
Valgrind does not run, measure nothing and say so.
