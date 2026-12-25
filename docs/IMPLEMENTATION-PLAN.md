# slug4rust: implementation plan

How slug4rust is built, slice by slice, for a reader who knows the design ([`DESIGN.md`](DESIGN.md)) and nothing
else. Each slice is a branch from `main`, its tests written first and seen failing, `just stage1` and `just stage2`
green on every commit, merged at the owner's word.

## 1. The house rules

[`CLAUDE.md`](../CLAUDE.md) holds them: one object per file, a record a file of its own with no test of its own,
integration tests only (each crate's `tests/`, mirrored one file per source file, `<file>_tests.rs`, AAA, named
`<method>_<description>_<outcome>`), `use` imports, no `&mut` input parameters, dependencies through the single
constructor, `pub mod` only in `mod.rs` and `lib.rs`, the header of `docs/header.txt` on every `.rs` file. No
`#[ignore]`, no committed `*.proptest-regressions`. `unsafe` is forbidden in every crate: the trampolines need none.

## 2. The workspace

```
Cargo.toml            members: core cli host board validation xtask; fixture excluded
core/                 slug4rust-core, lib `slug4rust`: no_std + alloc, no dependency
host/                 slug4rust-host, lib `slug4rust_host`: the profile target's main
cli/                  cargo-slug4rust, lib `slug4rust_cli`: the subcommand
board/                slug4rust-board: the name, until slice 6
validation/           runs the built subcommand over the fixture (publish = false)
xtask/                the gates, from serge4rust (publish = false)
fixture/              a workspace of its own: package `measured`, test target `slug`
```

## 3. The core's types

| folder | type | what it is |
|---|---|---|
| `run/` | `ScopeKey` (record) | a scope's name and number: `node`, `Some(1)` |
| | `ScopeTable` | assigns each key a slot on first use, up to `SLOTS` (256); refuses the 257th |
| | `Trampolines` | `slug4rust_scope_trampoline::<SLOT>` for every slot, never inlined, in a `[[fn; 16]; 16]` table built by a macro; and `slug4rust_profile_trampoline`, the profile's |
| | `Run` | a profile's run: its name and seed, the scope table and the open slots behind `RefCell`s; `scope(name, body)` and `scope_numbered(name, number, body)` run the body in its slot's trampoline and return what it returns; a scope already open, or one past the table, is recorded as the run's failure and its body run without a trampoline, so the profile completes and the failure is reported |
| | `RunFailure` | `ScopeReopened { name }`, `TooManyScopes { name }`, `DotInName { name }` |
| | `Profile` (record) | `name`, `seed`, `body: fn(&Run)` |
| `report/` | `ScopeMap` | what a run writes for the subcommand: profile, seed, failure, and each slot's key |
| | `JsonWriter` | the core's own writer, keys in a fixed order (stingy4rust's) |
| `callgrind/` | `CallgrindCosts` | Callgrind's output file read into each function's own and inclusive `Ir`: a function's cost lines, and the inclusive cost of each call it makes |
| | `TrampolineSymbol` | a v0 symbol read for its slot: `...trampolineKj<hex>_...` |
| | `FigureJoin` | the join of a scope map and the costs: `instructions`, each scope's `instructions` (inclusive) and `own_instructions` (exclusive), `(outside scopes)` |
| `budget/` | `Tolerance`, `ProfileBudget`, `Budget`, `Verdict`, `Comparison`, `Recording` | stingy4rust's, over instructions, keyed by `MeasuringTarget` (triple and CPU class) and profile, each profile with its `Conditions` (toolchain and Valgrind version); the verdict `ToolchainMoved` |
| `figures/` | `Figure` (record) | a figure's flat path and its count, stingy4rust's |

## 4. The cli's flow

`EntryPoint` over three ports: `CommandRunner` (cargo, the profile executable, valgrind), `FileStore` (reports, budget,
Callgrind's files) and `Clock`-free by design. `report` / `check` / `record`:

1. `cargo metadata --format-version 1 --no-deps`: the package with a test target named `slug`, or `--package`
   (`TargetFinder`); the budget read, unless only a report is asked for.
2. `valgrind --version` first (`ValgrindVersion`), then `rustc -vV` in the workspace (`ToolchainReader`): the triple
   and the version line.
3. `cargo build --release --package P --test slug --target <musl triple> --target-dir <target>/slug4rust/build
   --message-format=json-render-diagnostics`, with the project's own flags and its symbols kept (`ProfileBuilder`): the
   `slug` executable's path from the compiler-artifact message.
4. The executable run once natively (`ProfileLister`): the profiles' names from its scope maps, and a failed run found
   in seconds.
5. Per profile (`ProfileCounter`): `valgrind -v --log-file=<log> --tool=callgrind --demangle=no --dump-instr=no
   --compress-strings=no --compress-pos=no --callgrind-out-file=<out> <exe>`, with `SLUG4RUST_PROFILE` and
   `SLUG4RUST_REPORT`; the CPU class from the log's `Arch and hwcaps` line; `FigureJoin` over the scope map and the
   costs. A profile new to the budget is counted twice and must agree (`ProfileMeasurer`, ADR-FirstRunRunsTwice).
6. Print (table or JSON), compare (`check`), or write the budget (`record`).

## 5. Slices

### Slice 0 -- scaffolding

The workspace of section 2 with every crate empty but its root; the fixture's skeleton (`measured` with a `slug`
target whose `main` exits 0); `xtask` with serge4rust's gates in stingy4rust's order -- technology-free core (no
dependency, `no_std`, `forbid(unsafe_code)`), stern4rust, cargo-shear, dry4rust (floor 25, an empty baseline), crap4rust,
twin4rust, iceberg4rust, cargo-deny; the `justfile` (`stage1`: fmt, clippy `-D warnings`, the core checked for
`thumbv7em-none-eabihf`, tests; `stage2`: `cargo xtask stage2`; `hooks`); `.githooks/commit-msg`; `stern4rust.toml`,
`deny.toml`; CI on Linux, Windows and macOS, Valgrind installed on Linux. **Done when** both stages are green.
Stage 2 has grown since with the family's gates: grout4rust and shuck4rust behind stern4rust (the house rules split in
three), octopus4rust and mudball4rust behind cargo-shear, and xtask's own budget last (slice 4); `DESIGN.md`, section 9,
holds today's order.

### Slice 1 -- scopes, runs and the scope map

`scopes/`, `run/`, `profiles/`, `report/` of section 3, tests first: a key's slot is stable; the 257th key is refused;
a body's value comes back through its scope; a scope reopened inside itself is the run's failure and its body still
runs; the scope map's JSON is exact. `host`: `ProfileMain` (env `SLUG4RUST_PROFILE`, `SLUG4RUST_REPORT`, `--list`),
`ProcessEnvironment`, `FileReportSink`, as stingy4rust's. **Done when** the fixture's `slug` target, given a profile,
writes its scope map.

### Slice 2 -- Callgrind's costs

`callgrind/` of section 3, tests first over Callgrind files recorded from the fixture and committed as test data: a
function's own cost; a call's inclusive cost; a trampoline's slot from its v0 symbol; the join's inclusive, exclusive
and outside figures, by construction from the recorded files. **Done when** the join reproduces, from a recorded run,
the counts the design's spike found (section 5 of the design).

### Slice 3 -- the subcommand

`budget/` and the cli of section 4, tests first with fake ports; then `validation/` running the built subcommand over
the fixture under Valgrind: `report` prints the fixture's figures; `check` against a budget passes, fails on an over,
admits a gain, reports `unbudgeted`, `missing` and `toolchain moved`; `record` writes the budget; a profile new to the
budget is run twice. Valgrind missing is exit 2, named. **Done when** `cargo slug4rust check` in the fixture exits 0.
The validation records its own budget in a scratch file and edits it, so it holds on any machine; its tests are
compiled on Linux alone, where Valgrind runs. The profiles that cannot be counted -- `reopened`, a scope inside itself,
and `wandering`, a count that moves with the clock -- live in `fixture/broken`, a workspace of its own, so a check of
the fixture never meets them.

### Slice 4 -- the fixture's profiles and the own budget

The fixture's profiles: `empty` (no scopes), `loop` (a loop of known length in a scope), `nested` (a scope in a scope),
`numbered` (one name, three numbers); `reopened` and `wandering` in `fixture/broken`. Their budget recorded by the
tool, reviewed against the counts the profiles are built to have; xtask's own-budget gate, last in stage 2, run on Linux
and elsewhere left out by name. It was left out on CI too, until a runner counted the static build's figures exactly
as the laptop had (the owner's decision of 2026-12-07).
README's usage. **Release 0.1.0** at the owner's word.

### Slice 5 -- IBFT

In `etheram-ibft`: the `slug` target over the stingy scenarios of `measurements/budget`, the closure form of its
instruments around a node's step, the first budget recorded before any change, and a serge4rust `SlugGate` in its stage
2 after stingy's.

### Slice 6 -- boards

After a spike with the owner (design section 11).
