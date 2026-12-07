# slug4rust

A cargo subcommand that holds a Rust codebase to **instruction budgets**: the
instructions each fixed load profile executes, counted by scope and
deterministically, and checked in CI -- so what a change costs in work is seen,
and what it saves is kept.

**0.1 counts on hosts**: `cargo-slug4rust`, the subcommand, built from
`slug4rust-core` and `slug4rust-host`. Microcontrollers come later:
`slug4rust-board` is not published in this release, its name reserved at
0.0.1.

It is the speed sibling of [stingy4rust](https://github.com/umbgtt10/stingy4rust),
which holds a codebase to budgets of heap, storage and wire bytes. Like it,
slug4rust measures **counts, never time**: a duration differs between machines
and between runs, and a figure that moves with nothing changed would be read as
a change. The instructions a deterministic profile executes, counted under
Callgrind, do not.

## What it does

- **Instructions**: Valgrind's Callgrind counts every instruction a profile
  executes -- its `Ir` -- the same on every run of the same program.
- **Scopes**: a scope's body runs inside a never-inlined trampoline, one per
  scope, so Callgrind's inclusive count of the trampoline is the scope's figure;
  less the scopes inside it, its own. What runs outside every scope is a figure
  too.
- **Budgets**: one file at the workspace root, keyed by target triple, the CPU
  class Valgrind presents, and profile, each profile with the toolchain and the
  Valgrind it was recorded under. Zero tolerance unless a figure is given one:
  a run fails on growth and admits a gain, and the budget is re-recorded
  deliberately, as a baseline is.
- **Determinism, checked**: a profile new to the budget is counted twice, and
  figures that differ are refused before a budget exists to be flaky.
- **Reports**: a table for a person, JSON for a gate.

A project keeps its profiles in a test target of its own named `slug`, with no
harness, depending on `slug4rust-core` and `slug4rust-host`:

```toml
[dev-dependencies]
slug4rust-core = "0.1"
slug4rust-host = "0.1"

[[test]]
name = "slug"
path = "tests/slug.rs"
harness = false
```

```rust
static PROFILES: [Profile; 1] = [Profile { name: "steps", seed: 2026, body: steps }];

fn steps(run: &Run) {
    for number in 1..=4 {
        run.scope_numbered("node", number, || {
            // one node's step of the project's own system, under a fixed load
        });
    }
}

fn main() -> ExitCode {
    ProfileMain::new(&PROFILES, &ProcessEnvironment, &FileReportSink).run()
}
```

A profile runs on one thread; a scope already open is not opened inside itself.
Counted, it runs in slug4rust's work directory under the target directory,
with an environment of `SLUG4RUST_PROFILE` and `SLUG4RUST_REPORT` alone: where
the stack starts moves what a copy executes, so every run starts it alike.

## Usage

Valgrind is required, and runs on Linux: `sudo apt install valgrind`. The
profile target is built static, for the host's musl target -- so the C library
counted is the Rust toolchain's, never the host's -- which the toolchain needs:
`rustup target add x86_64-unknown-linux-musl`, or the target in
`rust-toolchain.toml`. A dependency with C code needs a C compiler that can
target musl.

```
cargo slug4rust report [--package P] [--profile NAME] [--format table|json]
cargo slug4rust check  [--package P] [--profile NAME] [--format table|json] [--budget PATH]
cargo slug4rust record [--package P] [--profile NAME] [--budget PATH]
```

- `report` builds the profile target in release, counts each profile under
  Callgrind and prints its figures; no budget is read.
- `check` counts them and holds every figure against the budget,
  `slug4rust-budget.json` at the workspace root unless `--budget` names
  another; it never writes.
- `record` counts them and writes their figures as the budget of this triple
  and CPU class -- every profile, or the one named -- keeping the tolerances of
  figures still measured. Recording is deliberate: the gate never records on its
  own.

The package is the one with a test target named `slug`, or the one `--package`
names. The profile target is built in release, for musl, with the project's own flags --
its configuration's `rustflags`, or the `RUSTFLAGS` its shell exports -- into
`target/slug4rust/build`, so the profile build never invalidates the project's
own. Its symbols must be in Rust's v0 mangling, rustc's default; on a toolchain
whose default is still the legacy one, add `-C symbol-mangling-version=v0` to
the project's rustflags.

| exit code | means |
|---|---|
| 0 | within budget -- gains included, with a hint to record them |
| 1 | a figure over its budget, measured with none, budgeted and not measured, or measured under another toolchain or Valgrind |
| 2 | unable to measure: no Valgrind, no profile target, a build that failed, a run that failed or counted differently twice, a budget that cannot be read |

**Machines.** A figure is exact for one program, one compiler, one Valgrind and
one CPU class -- and for no particular libc, the profile target being static.
Valgrind presents one fixed processor to every host of a class, and every
x86-64 host since 2013 or so is of one class. A run under another toolchain or
Valgrind reports every figure as `toolchain moved` and exits 1, asking for a
re-record. A machine of another CPU class finds its figures unbudgeted: record
a budget for its class too, or pin the CPU-dispatching crates to their portable
backends in `[target.x86_64-unknown-linux-musl] rustflags`, which reaches the
profile build alone, so every class counts alike.

## Design

- [`docs/DESIGN.md`](docs/DESIGN.md): what it counts and exactly how -- Callgrind, scopes as trampolines, determinism,
  the subcommand, budgets and the gate -- decided on 2026-12-07.
- [`docs/IMPLEMENTATION-PLAN.md`](docs/IMPLEMENTATION-PLAN.md): how it is built, slice by slice.
- [`docs/ADRs/`](docs/ADRs/README.md): each decision, and what forced it.
- [`CLAUDE.md`](CLAUDE.md): the repository's rules.

## Licence

MIT -- see [`LICENSE`](LICENSE).
