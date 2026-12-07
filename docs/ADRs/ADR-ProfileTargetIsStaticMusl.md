# ADR-ProfileTargetIsStaticMusl

## Status

- **Status:** Accepted
- **Date:** 2026-12-07

## Context

A figure is worth gating on only if the same commit gives the same figure on every machine that measures it. Under
Valgrind, the processor is not what varies: Valgrind presents a fixed model for each capability class -- this AMD
Ryzen 7 7735HS runs as an Intel Core i7-4910MQ, its SHA extension hidden, nothing past AVX2 -- so code that picks an
implementation from the CPU picks the same one on every host of a class. The host's C library is what varies. A
profile target built for `x86_64-unknown-linux-gnu` links the host's glibc dynamically, and its `malloc`, `free` and
`memcpy` run inside the counted scopes: 0.8% to 14% of each of IBFT's profiles on 2026-12-07, under glibc 2.43, where
CI's Ubuntu 24.04 carries 2.39. Nothing recorded the libc, so a figure moved by another glibc would have read as a
growth or a gain.

The decision of 2026-12-07 that named slug4rust said a statically linked musl profile binary, so both laptops count
alike; the design that followed lost it.

## Decision

**The profile target is built for the host's linux-musl twin** -- `x86_64-unknown-linux-musl` on an
`x86_64-unknown-linux-gnu` host -- and so is static, its libc the Rust toolchain's own, the same on every host that
builds with that toolchain. The budget is keyed by that triple. A host with no linux-musl twin is unable to measure,
named.

## Forcing constraints / Evidence

IBFT's profile target, built for musl on 2026-12-07: static-pie, and under Callgrind every instruction but six counted
inside the binary itself. Its figures rose with musl's allocator -- `hundred-blocks` 281 to 315 million,
`signed-blocks` 908 to 919 million -- while the protocol's own code counted as before: the fixture's `loop` scope
executed 5,027 instructions under either libc.

## Rejected alternatives

- **Recording the glibc version as a condition**: the laptops would fight over one budget whenever their distributions
  differ, and CI would never match.
- **A Rust allocator under glibc**: `memcpy` and the rest would still be the host's.
- **Leaving it**: a figure that moves with the host is read as a change of the code.

## Consequences

A project adds the musl target to its toolchain (`rust-toolchain.toml`'s `targets`, or `rustup target add`); a
dependency with C code needs a C compiler that can target musl. musl's allocator executes more than glibc's, so a
figure is higher than a glibc build's would be -- the budget holds a change against the same build, never against
another libc. A host of another capability class still presents another processor: a project pins its dispatching
crates to their portable backends in `[target.<musl triple>] rustflags`, which reaches the profile build alone.
