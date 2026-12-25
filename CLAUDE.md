# slug4rust

## Meaning

`slug4rust` is a `cargo` subcommand that holds a Rust codebase to budgets of
**instructions executed**, measured under fixed, deterministic load profiles
the codebase writes, counted by Valgrind's Callgrind, by scope, and checked in
CI: growth fails, a saving passes and is reported. It counts; it never times.

The repository is a workspace. `core/` publishes as `slug4rust-core`, library
`slug4rust`: the scopes and their trampolines, runs and profiles, the scope
map, Callgrind's costs and their join into figures, the budgets and the
comparison -- `no_std`, safe, free of every technology. `host/` publishes as
`slug4rust-host`: the profile target's `main`. `cli/` publishes as
`cargo-slug4rust`, library `slug4rust_cli`: the command line and the adapters.
`board/` reserves `slug4rust-board` until the boards' slice. `validation/` runs
the built subcommand against the corpus in `fixture/`, a workspace of its own
outside this one; `xtask/` runs the gates.

`docs/DESIGN.md` is the design, decided on 2026-12-07; `docs/ADRs/` holds the
decisions and what forced them; `docs/IMPLEMENTATION-PLAN.md` is how it is
built, slice by slice. Read the design and the plan before changing anything.

## Boundary Rule

This repository is **SELF-CONTAINED**.

The LLM **SHALL NOT cross its boundaries without asking**.

That means:
- do not inspect, edit, or rely on files outside `slug4rust/` unless the user
  explicitly asks
- do not pull assumptions from sibling repositories or crates
- do not propose cross-repository changes by default

Slice 0 copied its scaffolding's shape from `../stingy4rust`, read-only, at the
owner's word; the gates come from serge4rust, a dependency like any other.

## Quality Gates

### Mandatory after every change

Run:

`just stage1`
`just stage2`

If either gate is not green, the work is not complete.

Stage 1 is formatting, clippy over every target with warnings as errors, the
core's check for `thumbv7em-none-eabihf` -- it is `no_std`, and a host build
proves nothing about that -- and the tests. Cargo built-ins only.

Stage 2 is `cargo xtask stage2`, its gates from serge4rust, in this order:

| gate | asks |
|---|---|
| technology-free core | does `core` name no dependency, carry `#![no_std]` and `#![forbid(unsafe_code)]`, reach no `std` |
| `cargo stern4rust` | do the house coding rules hold |
| `cargo grout4rust` | do the house design rules hold |
| `cargo shuck4rust` | do the house test rules hold |
| `cargo shear` | is every declared dependency used, in the section that uses it |
| `cargo octopus4rust` | does any struct write two of its collaborators on one path in too many methods, or tangle them beyond a threshold or `octopus4rust-baseline.json` |
| `cargo mudball4rust` | does every dependency, between files and between crates, follow the folder tree as one DAG, and has no crate grown more entangled than `mudball4rust-baseline.json` |
| `cargo dry4rust` | did this change add duplicated code (floor 25, zero ceilings against `dry4rust-baseline.json`) |
| `cargo crap4rust` | is any function complex and untested |
| `cargo twin4rust` | does every source file have a mirrored test file |
| `cargo iceberg4rust` | is any file's private implementation risk too high |
| `cargo deny` | do the dependencies carry an advisory, a refused licence or a foreign source |
| own budget | does this checkout's subcommand hold the fixture to `fixture/slug4rust-budget.json` |

octopus4rust measures every struct that holds injected collaborators, and
runs before mudball4rust, for stern4rust's reason: its corrections move methods
off a struct and create files, which the folder rule then measures. No struct
reached a threshold when the gate arrived (2026-12-25), so there is no
baseline file; the gate was adopted, and merged into `main`, at the owner's
word.

mudball4rust holds every import between a crate's files, and every dependency
between the workspace's crates -- dev-dependencies included -- to one DAG that
follows the folder tree, and ranks each crate and the workspace by NCCD against
`mudball4rust-baseline.json`. The workspace reached zero offences when the gate
arrived (2026-12-25), so the baseline holds only the figures; it was recorded,
and the change merged into `main`, at the owner's word. Re-record it only to
record figures lower, at the owner's word: `cargo mudball4rust
--write-baseline`.

Valgrind is needed for the validation and the own budget:
`sudo apt install valgrind`. The validation is compiled on Linux alone, and the
own budget runs on Linux, CI included; elsewhere it is left out, its line in
the stage saying why. A runner whose Valgrind moves reads `toolchain moved`
until the budget is re-recorded, as a toolchain bump does.

### Every commit carries core's scores

Every commit message carries the grip and braintax of `core`, scored as the
commit stages it, by `.githooks/commit-msg`. `just hooks`, once a clone. Never
`--no-verify`.

## Strict Rules

### Test preservation

**NEVER remove a test without explicitly asking the user first.**

### Assertion integrity

**NEVER relax a test assertion without explicitly asking the user first.**

### Test first

Every change starts with a test seen failing for the reason expected.

### No ignored tests, no regression files

No `#[ignore]`. `*.proptest-regressions` files are never committed.

### Figures are not edited to pass

A fixture figure, a budget or a tolerance is never changed to make a gate pass.
A figure that differs is investigated; a budget is re-recorded only in the
slice that introduces its figures, or at the owner's word.

### What only the owner does

Merging into `main`, publishing, tagging, re-recording a budget or a baseline,
changing an ADR, adding a dependency to `core`, reserving a crate name.

## User coding standards

- one object per file; a record -- public fields and derives, no behaviour --
  is a file of its own and has no test of its own
- do not use fully qualified paths; use `use` imports instead
- no re-export modules: every `use` names the module that defines the item
- integration tests only, under each crate's `tests/`, or `validation/tests/`
  when the subject is the whole tool
- no unnecessary comments in code
- no `&mut` input parameters; prefer return values (`&mut self` is allowed in
  traits and impl blocks)
- all dependencies injected through the single constructor, as traits where a
  test needs a fake
- only use `pub mod` in `mod.rs` and `lib.rs`
- one test file per source file, named `<source file name>_tests.rs`
- in `all_tests.rs`, reference test files one by one without `#[path = ...]`
- AAA (`Arrange`, `Act`, `Assert`) in tests, blank lines between the sections;
  `// Arrange & Act` or `// Act & Assert` where two merge
- the header of `docs/header.txt` on every Rust source file
- **test naming**: `<method>_<description>_<outcome>` where `<method>` is the
  function called in the Act section
