# Changelog

All notable changes to `cargo-slug4rust` and its crates are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

### Changed

- Stage 2 runs grout4rust and shuck4rust right behind stern4rust, on
  serge4rust 0.3.5: the design rules and the test rules, stern4rust's own
  until it split into three tools at 0.28. Every member holds them, with no
  baseline. CI installs both.
- `cargo-slug4rust`'s library moves seven of its modules, so that no file in a
  subfolder imports a file of the folder above it and `formats/` and
  `profiles/` no longer import each other; nothing else changes. `Unable`, the
  error the `CommandRunner` port returns, sits beside the ports, and the ports
  beside the system they stand for, since `src/` and `tests/` already hold the
  five subfolders stern4rust allows a directory; `ScopeMapFile`, read only by
  the profiles, sits among them. The paths change:
  - `slug4rust_cli::unable` -> `slug4rust_cli::system::ports::unable`
  - `slug4rust_cli::ports::command_output` -> `slug4rust_cli::system::ports::command_output`
  - `slug4rust_cli::ports::command_runner` -> `slug4rust_cli::system::ports::command_runner`
  - `slug4rust_cli::ports::file_store` -> `slug4rust_cli::system::ports::file_store`
  - `slug4rust_cli::ports::invocation` -> `slug4rust_cli::system::ports::invocation`
  - `slug4rust_cli::ports::store_failure` -> `slug4rust_cli::system::ports::store_failure`
  - `slug4rust_cli::formats::scope_map_file` -> `slug4rust_cli::profiles::scope_map_file`
- Stage 2 runs cargo-mudball4rust right behind cargo-shear, on serge4rust
  0.3.6: every import between a crate's files, and every dependency between
  the workspace's crates, follows the folder tree as one DAG, and no crate's
  figure rises above `mudball4rust-baseline.json`, which holds no offence.
  CI installs the tool.
- Stage 2 runs cargo-octopus4rust right before cargo-mudball4rust, on
  serge4rust 0.3.7: no struct holding injected collaborators writes two of
  them on one path in too many methods, or tangles them beyond a threshold.
  None does, so there is no baseline. CI installs the tool.

## [0.3.0] - 2026-12-07

`Run` is `Clone`, its clones sharing its scopes; `Run::new` and
`Run::failure` are no longer `const`, which is why this release is breaking.
`slug4rust-host` changes only its version; `slug4rust-board` is still not
published, its name reserved at 0.0.1.

### Added

- A run's clones share its scopes. A harness that measures through something
  it must own past the profile's borrow -- a simulated cluster that keeps its
  instruments as a `'static` box -- holds a clone of the run, and every scope
  the clone opens is the run's: its slot, its parent, its failure.

### Changed

- `Run::new` and `Run::failure` are no longer `const fn`: the run's state is
  one `Rc` a field. The fixture's figures move: its profiles' first
  allocation inside the trampoline costs 665 instructions more under musl's
  allocator, whose heap the run's four allocations before it have changed,
  and opening a nested scope 5 more, for the indirection.

## [0.2.0] - 2026-12-07

Every figure moves: the profile target is built static, for musl. Budgets are
re-recorded -- they are now keyed by the musl triple. `slug4rust-core` and
`slug4rust-host` change only their version; `slug4rust-board` is still not
published, its name reserved at 0.0.1.

### Changed

- The profile target is built for the host's linux-musl twin --
  `x86_64-unknown-linux-musl` on an x86-64 Linux host -- so it is static, and
  the C library counted is the Rust toolchain's, never the host's. Under
  glibc, 0.8% to 14% of a profile's instructions ran in the host's `malloc`,
  `free` and `memcpy`, which differ from one glibc to the next and were never
  recorded: another distribution's glibc read as a growth or a gain. The
  budget is keyed by the musl triple. The toolchain needs the target
  (`rustup target add x86_64-unknown-linux-musl`); a host with no linux-musl
  twin is unable to measure, named. musl's allocator executes more than
  glibc's, so figures rise.

## [0.1.2] - 2026-12-07

A fix to the subcommand: the API, the figures, the budget file and the exit
codes are as in 0.1.1, and no figure moves. `slug4rust-core` changes one
message; `slug4rust-host` only its version. `slug4rust-board` is still not
published, its name reserved at 0.0.1.

### Fixed

- The profile build keeps the project's own flags. It set `RUSTFLAGS` to
  `-C symbol-mangling-version=v0 -C force-frame-pointers=no`, and cargo takes
  a build's flags from one source alone, so every `rustflags` of the project's
  configuration was dropped -- a portable backend's `--cfg` among them, the
  one way to count alike on two CPU classes. Both flags were rustc's defaults
  already; the build now sets none, and figures do not move. A profile target
  without v0 symbols fails the join with a message naming the flag to add.

## [0.1.1] - 2026-12-07

A fix to the subcommand: the API, the figures' paths, the budget file and
the exit codes are as in 0.1.0. `slug4rust-core` and `slug4rust-host` are
unchanged but for the version they release together at.
`slug4rust-board` is still not published, its name reserved at 0.0.1.

### Fixed

- A figure no longer moves with the shell it is counted from. The program's
  arguments, environment and path sit on its initial stack, and their length
  moved how `memcpy` aligned copies into the stack: IBFT's `hundred-blocks`,
  recorded in one shell and checked in another, moved by 26 of 281 million
  instructions. Every counted run now starts alike: the profile target's copy,
  `./slug`, in the work directory, with `SLUG4RUST_PROFILE` and
  `SLUG4RUST_REPORT` its only environment.

## [0.1.0] - 2026-12-07

The host tool: a project's load profiles counted under Valgrind's Callgrind,
the instructions each executes reported by scope, held to a budget and
recorded as one, from `cargo slug4rust`. Microcontrollers come later:
`slug4rust-board` is not published in this release, its name reserved at
0.0.1.

### Added

- Scopes as trampolines (`slug4rust::run`): a scope's body runs inside a
  never-inlined function of its own slot, one of 256, so Callgrind's
  inclusive count of the trampoline is the scope's figure. A profile is a
  plain function in a registry, handed a `Run` whose `scope` and
  `scope_numbered` take the body as a closure and return what it returns. A
  scope reopened inside itself, a 257th scope or a name with a dot is the
  run's failure, its body still run.
- The scope map (`slug4rust::report`): what a run writes for the subcommand --
  each slot's name, number and the scope it is opened inside -- in JSON, keys
  in a fixed order.
- Callgrind's costs (`slug4rust::callgrind`): its output read into each
  function's own and inclusive instructions, each trampoline's slot read from
  its v0 symbol, and the join into figures: `instructions`, each scope's
  `instructions` and `own_instructions`, and `(outside scopes)`.
- Budgets (`slug4rust::budget`): stingy4rust's -- within, a gain, over,
  unbudgeted or missing, zero tolerance unless a figure carries one -- keyed
  by target triple and the CPU class Valgrind presents, each profile with the
  toolchain and Valgrind it was recorded under; a run under others reports
  every figure as `toolchain moved`.
- `slug4rust-host`: `ProfileMain`, a profile target's `main`, which runs each
  profile and writes its scope map to the file `SLUG4RUST_REPORT` names,
  exiting 2 if a run failed.
- `cargo slug4rust report|check|record`: finds the package whose `slug` test
  target holds the profiles, builds it in release with v0 symbols into a
  target directory of its own, lists the profiles with one native run, counts
  each under Callgrind, and prints a table or JSON; exits 0 within budget, 1
  over it, 2 unable to measure. A profile new to the budget is counted twice
  and must agree.

## [0.0.1] - 2026-12-07

### Added

- The names reserved: `cargo-slug4rust`, `slug4rust-core`, `slug4rust-host`
  and `slug4rust-board`.

[0.3.0]: https://github.com/umbgtt10/slug4rust/releases/tag/v0.3.0
[0.2.0]: https://github.com/umbgtt10/slug4rust/releases/tag/v0.2.0
[0.1.2]: https://github.com/umbgtt10/slug4rust/releases/tag/v0.1.2
[0.1.1]: https://github.com/umbgtt10/slug4rust/releases/tag/v0.1.1
[0.1.0]: https://github.com/umbgtt10/slug4rust/releases/tag/v0.1.0
[0.0.1]: https://crates.io/crates/cargo-slug4rust/0.0.1
