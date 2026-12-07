# ADR-ScopesAreTrampolines

## Status

- **Status:** Accepted
- **Date:** 2026-12-07

## Context

A scope -- one node, one component, one step -- needs a figure of its own. Callgrind cannot be asked from inside the
program how many instructions have run; it attributes instructions to functions, inclusive of what each calls. Its
client requests can dump statistics at a boundary, but a dump writes a whole profile file each time, and a profile
crosses scope boundaries thousands of times.

## Decision

**A scope's body runs inside a trampoline**: a never-inlined function, one per scope slot, `trampoline::<SLOT>`, from
a table the core instantiates. A run assigns a slot to each scope by name and number on its first opening; every
instruction executed inside any call of that trampoline is the scope's. Callgrind's inclusive cost of the trampoline is
the scope's inclusive figure; its children's subtracted, its own. The profile's body runs in one more, the profile
trampoline, whose inclusive cost is the profile's total.

**A scope takes its body as a closure** -- `run.scope_numbered("node", 1, || node.step())` -- because a guard, as
stingy4rust's scopes are, cannot put a body inside a function frame.

**The slot is read from the trampoline's symbol** in Rust's v0 mangling, which carries a const generic's value
(`trampolineKj2_` is slot 2, in hexadecimal); the run writes the scope map (slot, name, number) to its report for the
subcommand to join.

**A scope is not opened inside itself**: Callgrind counts a recursing function's nested calls twice in its inclusive
cost. The run refuses it, naming the scope.

## Forcing constraints / Evidence

The spike of 2026-12-07 (design section 5): three trampolines around loops of known length, one nested, run twice
under Callgrind 3.26.0 -- the same 331,521 instructions both times, and each trampoline's inclusive count exactly its
loop's, its nested trampoline's and its own call and return.

## Rejected alternatives

- **A dump at every boundary**: one profile file per boundary, thousands per run.
- **One run per scope, collecting only while it is open**: a run per scope, each 20 to 50 times slower than natively.
- **Guards, as stingy4rust's**: they cannot place a body in a frame.
- **The trampolines' addresses, read with `--dump-instr=yes`**: the fallback, not needed once v0 names carried the slot.

## Consequences

A harness that opens scopes with `entering` and `leaving` hooks gains a closure form. A run has as many scopes as the
table has trampolines; one more is refused, named. The trampolines cost a call and a return a scope opening, counted in
the scope's figure and the same on every run -- and a `black_box` of the trampoline's own slot, without which the
compiler merges the 256 identical functions into one (found in slice 1, under Callgrind: every scope counted as slot 0).
