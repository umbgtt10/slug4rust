# slug4rust

A cargo subcommand that holds a Rust codebase to **instruction budgets**: the
instructions each fixed load profile executes, counted by scope and
deterministically, and checked in CI -- so what a change costs in work is seen,
and what it saves is kept.

**In development.** This release reserves the names: `cargo-slug4rust`, the
subcommand, and `slug4rust-core`, `slug4rust-host` and `slug4rust-board`, the
libraries it will be built from. None of them measures anything yet, and the
subcommand fails on purpose, so no gate can take it for a pass.

It is the speed sibling of [stingy4rust](https://github.com/umbgtt10/stingy4rust),
which holds a codebase to budgets of heap, storage and wire bytes. Like it,
slug4rust measures **counts, never time**: a duration differs between machines
and between runs, and a figure that moves with nothing changed would be read as
a change. The instructions a deterministic profile executes, counted under
Callgrind, do not.

## Design

- [`docs/DESIGN.md`](docs/DESIGN.md): what it counts and exactly how -- Callgrind, scopes as trampolines, determinism,
  the subcommand, budgets and the gate -- decided on 2026-12-07.
- [`docs/IMPLEMENTATION-PLAN.md`](docs/IMPLEMENTATION-PLAN.md): how it is built, slice by slice.
- [`docs/ADRs/`](docs/ADRs/README.md): each decision, and what forced it.
- [`CLAUDE.md`](CLAUDE.md): the repository's rules.

## Licence

MIT -- see [`LICENSE`](LICENSE).
