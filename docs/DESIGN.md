# slug4rust: design

- **Status:** decided 2026-12-07, the owner's four answers; open questions in section 13
- **Sibling:** [stingy4rust](https://github.com/umbgtt10/stingy4rust), whose shape this follows wherever the
  measuring allows

## 1. The problem

A change that makes a protocol do more work per message is invisible to every gate the house runs. stingy4rust counts
what a run allocates, stores and sends; nothing counts what it computes. On 2026-12-07 the boards' flash work turned
one `collect` into a loop of inserts, and whether that cost speed was answered by a benchmark written by hand: four
times the work in one function, no cost on the boards because nothing there calls it. The owner, the same day: "we
seriously need the speed equivalent of stingy as a separate cargo crate."

slug4rust holds a codebase to **instruction budgets**: the instructions each fixed load profile executes, in total and
by scope, checked in CI, failing on growth and admitting a gain, re-recorded deliberately.

## 2. What it measures, and what it does not

**Instructions executed**, user space, counted by Valgrind's Callgrind: its `Ir` event. Per profile, the whole run;
per scope, every instruction executed while the scope is open, nested scopes included (inclusive).

**Never time.** The owner's decision for stingy4rust (its ADR-TimeIsNotMeasured) holds here unchanged: a duration
differs between the owner's two laptops on one commit, and between two runs on one, and a figure that moves with
nothing changed is read as a change. No timing column, not even an advisory one.

**Not cycles, not cache misses, not branch mispredictions**, in this release. They are what a CPU makes of the
instructions, and differ between CPUs; instructions are what the code asks for. Callgrind can simulate a cache and a
branch predictor deterministically; whether a figure of theirs earns a budget is section 13's first question.

Instructions are a proxy, and the design says so: two changes of equal instruction count can differ in speed. What an
instruction budget catches is **added work** -- an extra pass, a search where there was none, an allocation in a loop,
a sort compiled into a hot path -- which is what the house has found by hand each time.

## 3. Determinism

A figure is worth gating on only if the same commit gives the same figure on the owner's two laptops and in CI.
Callgrind counts the instructions the program executes under Valgrind's virtual CPU; what can still differ:

- **The program's own randomness.** A `HashMap` with a random seed visits buckets in a different order every run.
  Profiles are deterministic scenarios from a fixed seed, as stingy4rust's are, and use ordered maps or fixed hashers.
  `check` runs every profile twice on its first use in a workspace and refuses figures that differ (section 7).
- **Run-time CPU dispatch.** A crate that picks an implementation from the CPU's features at run time -- glibc's
  `memcpy`, `curve25519-dalek`'s SIMD backend, `sha2`'s -- executes different instructions on different CPUs. Valgrind
  presents the guest one of a few fixed CPU models, chosen by the host's capabilities, so two hosts of one class count
  alike; hosts of different classes may not. The budget is keyed by the **target triple and the Valgrind CPU class**
  (section 8), and a project that wants one figure everywhere configures its dispatching crates to their portable
  backends for the profile build (`.cargo/config.toml`'s `rustflags` for the profile package's `--cfg`s), as the
  README's determinism section shows.
- **The compiler.** A new `rustc` changes every figure. The budget records the toolchain; a figure measured under
  another is reported as `toolchain moved`, not as growth, and the budget is re-recorded with the bump, as the house
  re-records stingy's.
- **Valgrind itself.** Its version is recorded beside the toolchain, for the same reason.
- **The host's C library.** A profile target built for `linux-gnu` links the host's glibc, whose `malloc`, `free` and
  `memcpy` run inside the counted scopes -- 0.8% to 14% of IBFT's profiles -- and differ from one glibc to the next. The
  profile target is built for the host's linux-musl twin instead: static, its libc the Rust toolchain's own
  (ADR-ProfileTargetIsStaticMusl). Valgrind already presents one fixed processor to every host of a capability class.
- **The stack the program starts on.** Its arguments, its environment and the path it was started by sit on its initial
  stack, and their length moves where the stack starts, and with it how a copy into a buffer on the stack aligns:
  glibc's `memcpy` aligns its destination before its vector loop, so the same copy executes a few instructions more or
  fewer. Found in slice 5, on IBFT's first budget: recorded in one shell, checked in another whose environment was a
  few bytes longer, `hundred-blocks` moved by 26 of 281 million. So the subcommand starts every counted run alike: the
  profile target's copy, `./slug`, in its work directory, with an environment of `SLUG4RUST_PROFILE` and
  `SLUG4RUST_REPORT` alone, the report's a name relative to it. The fixture's `aligned` profile, a loop as long as a stack
  buffer sits past a 64-byte boundary, is the validation that would catch it again; musl's `memcpy`, unlike glibc's,
  does not depend on alignment, but a project's own code may.

## 4. The crates

| crate | role | `unsafe` |
|---|---|---|
| `slug4rust-core` (lib `slug4rust`) | figures, scopes and their trampolines, the profile registry, the report (JSON writer), budgets, comparison, recording. Technology-free, `no_std` + `alloc` | forbidden |
| `cargo-slug4rust` | the subcommand: builds a project's profile target, runs it under Callgrind, reads Callgrind's output into figures, prints, checks, records | forbidden |
| `slug4rust-host` | the profile target's `main` for hosted targets: environment, report sink, process exit | denied (none needed yet) |
| `slug4rust-board` | microcontrollers: a later slice (section 11) | -- |

The split is stingy4rust's: the counting that must be right is in a library with no technology; the subcommand holds
the processes and the files.

## 5. Scopes, by trampoline

A scope is a region of a run whose instructions are a figure of their own: one node of a cluster, one component, one
step. Callgrind cannot be asked, from inside the program, how many instructions have run; it attributes instructions
to **functions**, with each function's **inclusive** cost -- itself and everything it calls.

So a scope's body runs inside a function of its own: a **trampoline**, one per scope slot, never inlined.

```rust
#[inline(never)]
fn trampoline<const SLOT: usize, R>(body: &mut dyn FnMut() -> R) -> R { body() }
```

The core holds a table of 256 trampolines, instantiated by a macro over `SLOT` (0..=255), and the run assigns a slot to
each scope the profile opens, by name and number, on first use: `node 1` is slot 0 wherever it is opened, and every
instruction executed inside any call of its trampoline is that scope's. A scope opened inside another is nested in the
call tree, so its count is inside its parent's too: inclusive, as Callgrind reports it, and the report also derives
the **exclusive** figure (a scope's own, its children's taken away), which is the one a node's budget is usually about.

The run writes, before it ends, a small **scope map** -- slot, name, number -- to the report file; the subcommand reads
Callgrind's output for the trampolines' symbols and joins the two. A trampoline's symbol carries its slot only in
Rust's **v0 symbol mangling** (`-C symbol-mangling-version=v0`), where a const generic's value is part of the name --
`trampolineKj2_` is slot 2, the value in hexadecimal; the legacy mangling hides it behind a hash. v0 is rustc's default
(1.100.1 emits no legacy symbol at all), so the subcommand relies on it rather than setting it, runs Callgrind with
`--demangle=no`, and decodes the slot from the mangled name itself; a project on a toolchain whose default is still the
legacy mangling adds `-C symbol-mangling-version=v0` to its own rustflags, as the join's failure says.

**Proven by a spike, 2026-12-07**, Valgrind 3.26.0, rustc 1.100.1: three trampolines, slot 1 nested in slot 0, each
around a loop of known length, run twice under Callgrind: 331,521 instructions both times; slot 1's inclusive count
7 + 2,507 (its loop), slot 0's 11 + 5,014 + 2,514 (its loop and slot 1), slot 2's 7 + 10,007 -- each figure read from
Callgrind's file as a function's own cost plus its calls' inclusive costs, exactly what the loops executed and the
trampolines' calls and returns.

**No two trampolines compile alike.** Slice 1 found, under Callgrind, that 256 trampolines with one body -- call it,
return -- are merged by the compiler into one function: every scope counted as slot 0, and a nested scope as slot 0
recursing. Each trampoline therefore ends by passing its slot to `black_box`, a constant no other trampoline has; a
few instructions a call, the same on every run, counted in the scope. The fixture's `numbered` profile -- three scopes
of one name -- is the validation that would catch a merge again.

**A symbol is read up to its first `.`.** Slice 3 found, on the fixture's first run under the subcommand, the profile
trampoline renamed `...18profile_trampoline.llvm.154485844969345484`: LLVM suffixes a symbol it promotes out of its
codegen unit. A v0 symbol never holds a `.`, so whatever follows the first one is LLVM's or the linker's, not the name.

**A scope is not opened inside itself**: Callgrind's inclusive cost of a function that recurses counts the nested calls
twice. A run refuses to open a scope that is already open, naming it.

**Scopes are closures, not guards.** stingy4rust's scopes are guards a harness opens and drops; a guard cannot put a
body inside a function frame. A scope here takes the body:

```rust
run.scope_numbered("node", 1, || node.step(input));
```

A harness that today calls `entering(node)` and `leaving(node)` around a step -- IBFT's instruments -- gains a form
that takes the step as a closure; section 10.

**Outside every scope** is a figure too: the profile's total less what its outermost scopes executed -- the harness's
own work, the world's setup.

**What a scope costs.** The trampoline's call, a `black_box` and its return are the scope's own: 27 instructions around
the fixture's loop, 28 where the body captures its number. Opening the scope -- its slot looked up, the open slots and
the parents checked and kept -- runs before the trampoline is entered, in whatever encloses it: about 255 instructions an
opening, in the enclosing scope's own figure or outside every scope (slice 4's fixture budget: `nested`'s outer scope
owns 5,280 = 5,027 for its loop + 253 for opening `inner`; `numbered` pays 258 outside for each opening after its
first, whose first-use allocations make it about 780). It is the same on every run, so no budget moves with it; a scope
opened in a hot loop shows in its parent's own figure.

## 6. Runs and profiles

As stingy4rust: a project keeps its profiles in a test target of its own, here named **`slug`**, with no harness
(`harness = false`), whose `main` hands slug4rust a static registry of profiles -- plain functions with a name and a
seed. Run with `SLUG4RUST_REPORT` naming a file and `SLUG4RUST_PROFILE` naming one profile, it runs that profile on
one thread and writes the scope map and the profile's name to the report. The subcommand runs each profile in a
Callgrind process of its own, so one profile's figures never carry another's setup.

**A run's clones share its scopes.** A harness that measures through something it must own past the profile's borrow
-- a simulated cluster that keeps its instruments as a `'static` box -- holds a clone of the run, and every scope the
clone opens is the run's: its slot, its parent, its failure. Found on 2026-12-07, bringing a second protocol under the
tool; the state behind the clones is one `Rc` a field, allocated before the profile trampoline is entered.

```rust
static PROFILES: [Profile; 1] = [Profile { name: "hundred-blocks", seed: 2026, body: hundred_blocks }];

fn hundred_blocks(run: &Run) {
    let mut world = World::seeded(run.seed());
    for _ in 0..100 {
        for node in world.nodes() {
            run.scope_numbered("node", node.number(), || node.step());
        }
    }
}

fn main() -> ExitCode {
    ProfileMain::new(&PROFILES, &ProcessEnvironment, &FileReportSink).run()
}
```

Everything before the profile's body runs -- the process's start, the registry, the report's opening -- is the
harness's, and is not counted: the profile's body runs inside one more trampoline, the **profile trampoline**, whose
inclusive cost is the profile's total. Callgrind counts the whole process; the figures are read off the trampolines
alone, so no collection switch is needed.

## 7. The subcommand

```
cargo slug4rust report [--package P] [--profile NAME] [--format table|json]
cargo slug4rust check  [--package P] [--profile NAME] [--format table|json] [--budget PATH]
cargo slug4rust record [--package P] [--profile NAME] [--budget PATH]
```

1. Find the package with a test target named `slug`, or the one `--package` names (`cargo metadata`).
2. Build it: `cargo build --release --package P --test slug --target <the host's linux-musl twin>
   --message-format=json-render-diagnostics` with the
   project's own flags -- cargo takes a build's flags from one source alone, so setting `RUSTFLAGS` would drop every
   `rustflags` of the project's configuration, its portable backends' `--cfg`s among them (section 3) -- symbols kept
   (`CARGO_PROFILE_RELEASE_STRIP=none`), into a target directory of its own (`<target>/slug4rust/build`), so the profile
   build's settings never invalidate the project's own build; find the `slug` executable from cargo's JSON messages.
3. Run the executable once natively, every profile or the one named, its scope maps written: the profiles' names, and a
   run that failed -- a scope reopened, too many scopes -- found in seconds rather than under Valgrind.
4. For each profile: run `valgrind -v --log-file=<log> --tool=callgrind --demangle=no --dump-instr=no
   --compress-strings=no --compress-pos=no --callgrind-out-file=<out> <exe>` with `SLUG4RUST_PROFILE` and
   `SLUG4RUST_REPORT` set -- Valgrind's verbose log in a file of its own, so the profile's own errors still show; read
   the CPU class from the log, the scope map, and Callgrind's file for each trampoline's inclusive `Ir` -- its own cost
   lines plus the cost lines of the calls it makes; compute exclusive figures.
5. `report` prints; `check` compares with the budget; `record` writes it.

Valgrind is a requirement, checked first: `valgrind --version` failing is "unable to measure" (exit 2), naming it.

**The first run of a profile in a workspace** (no figures of it in the budget yet) runs it twice and refuses figures
that differ -- the program's own nondeterminism, caught where it starts rather than as a flaky gate later.

## 8. Figures, the report, budgets and the gate

**Figure paths** are stingy4rust's flat, dot-joined form:

- `instructions` -- the profile's total;
- `scopes.node 1.instructions` -- inclusive;
- `scopes.node 1.own_instructions` -- exclusive;
- `scopes.(outside scopes).instructions`.

**The budget**: one file at the workspace root, `slug4rust-budget.json`, keyed by **target triple, Valgrind CPU class**
and profile, holding each figure, its tolerance, the toolchain and the Valgrind version it was recorded under. The
class is the hardware capabilities Valgrind names on its verbose start -- `Arch and hwcaps: AMD64, LittleEndian,
amd64-cx16-lzcnt-rdtscp-sse3-ssse3-avx-avx2-bmi-f16c-rdrand-rdseed-fma` on the owner's laptop -- read from the
measuring run's own output (`-v`), so no run is spent on it.

**Tolerance** is per figure, zero by default as stingy4rust's is: an instruction count is exact, and a change of one
instruction is a change. A figure may carry `{ "absolute": N }` or `{ "relative": 0.001 }`, stingy4rust's, where a
project decides it may drift.

**Verdicts** per figure: `within`, `gain` (below budget: admitted, with a hint to record), `over`, `unbudgeted`
(measured, no budget), `missing` (budgeted, not measured), and `toolchain moved` (the run's toolchain or Valgrind
differs from the record's: every figure is reported, none judged, exit 1 so the gate asks for a re-record).

**Exit codes**, stingy4rust's: 0 within (gains included), 1 a verdict that fails, 2 unable to measure.

**The gate**: a serge4rust gate, `SlugGate`, running `cargo slug4rust check` in stage 2, beside stingy's.

## 9. How the tool holds itself

The house's: stage 1 (fmt, clippy pedantic + nursery with `-D warnings`, tests, the core checked for
`thumbv7em-none-eabihf`) and stage 2 through serge4rust (technology-free core, stern4rust, grout4rust, shuck4rust,
cargo-shear, octopus4rust, mudball4rust, dry4rust, crap4rust, twin4rust, iceberg4rust, cargo-deny, then xtask's own
budget), TDD, one struct per file, mirrored tests. The core is technology-free:
`alloc` only. A fixture workspace with a `slug` target of its own -- profiles whose instruction counts are known by
construction (a loop of N additions; a scope inside a scope) -- is the validation's subject, run under Valgrind by a
validation package stage 1 runs, and a budget for it is slug4rust's own gate, as stingy4rust keeps one -- last in stage
2, on Linux, CI included. Off Linux, Valgrind does not run, and the gate is left out, its line in the stage saying why.
On 2026-12-07 GitHub's ubuntu-latest presented the CPU class the budget was recorded under, ran the same Valgrind, and
counted every one of the fixture's figures as the owner's laptop had: with the profile target static, a CI runner is a
machine like any other. A machine of another CPU class gets an entry of its own in the budget, recorded there at the
owner's word; a runner whose Valgrind moves reads `toolchain moved` until the budget is re-recorded, as a toolchain
bump does.

## 10. The first consumer: IBFT

IBFT's stingy profiles (`measurements/budget`: discovery, hundred-blocks, hundred-transfers, view-changes,
partition-healed, signed-blocks) are deterministic and single-threaded, with a scope per node. They gain a second
thin target, `slug`, over the same scenarios; the instruments seam that opens a node's scope gains a closure form, so
the step runs inside the node's trampoline. The first budget is recorded before any change, so the first change after
it is measured against it.

## 11. Microcontrollers (a later slice)

Instructions on the host are not the boards' cycles. Two paths, decided with the owner when the slice comes:

- **QEMU** with an instruction-counting plugin, the profile target built for `thumbv7em-none-eabihf`: deterministic
  Cortex-M instruction counts without a board;
- **the M7's cycle counter** (DWT `CYCCNT`) on the boards themselves: real cycles, the paper's kind of figure, read by
  `slug4rust-board` around each scope and sent over the boards' telemetry; deterministic only as the board is.

## 12. Slices

0. Scaffolding: the workspace, the gates, the fixture's skeleton. (The trampoline spike ran on 2026-12-07, before the
   slice: section 5.)
1. The core: figures, the scope table and trampolines, runs and profiles, the report's JSON.
2. Callgrind's output: the reader and the join with the scope map.
3. The subcommand: discovery, build, run, `report`; then budgets, `check`, `record`; the twice-run rule.
4. The fixture's profiles, their budget, slug4rust's own gate; release 0.1.0.
5. IBFT: the `slug` target over its stingy scenarios, the closure form of its instruments, the first budget, the gate.
6. Boards, after a spike with the owner.

## 13. Open questions

1. **Cache and branch figures.** Callgrind's `--cache-sim=yes` and `--branch-sim=yes` are deterministic too, and catch
   what instruction counts miss (a scattered walk over memory). Proposal: not in 0.1.0; reconsidered after IBFT's first
   budget shows what instructions alone miss.
2. ~~The trampolines' names.~~ Settled by the spike of 2026-12-07 (section 5): v0 mangling carries the slot through
   Callgrind's `--demangle=no` output. The addresses' fallback is not needed.
3. **Valgrind on the second laptop and in CI.** Callgrind must be installed wherever the gate runs; on Windows and macOS
   (CI's other legs) it does not exist, and the gate there says so and measures nothing. On Linux CI it runs: a runner
   reproduced the fixture's budget exactly on 2026-12-07. Whether another Valgrind version counts alike is still open.
   If it does, the Valgrind version could become a recorded note rather than a condition that reads `toolchain moved`,
   and a machine on another Valgrind would check against the same budget. The test: the fixture's and IBFT's profiles
   counted under Valgrind 3.22 (Ubuntu 24.04's) beside 3.26, the table showing budget and measurement side by side.
   Three ways to get 3.22, left to the owner on 2026-12-07: build it from upstream's release into `/tmp` (upstream's
   build scripts run on the machine); run it in an Ubuntu 24.04 container (no container runtime is installed yet); or
   skip it, and re-record on every Valgrind bump, as on a toolchain bump.
4. ~~The project's own `rustflags`.~~ Settled on 2026-12-07 (0.1.2): the profile build set `RUSTFLAGS` to
   `-C symbol-mangling-version=v0 -C force-frame-pointers=no`, which replaced whatever `rustflags` a project configures
   -- cargo merges no two sources -- and both flags were rustc's defaults already. The build now sets none; the
   `configured` fixture, whose profile target compiles only with its configuration's `--cfg`, is the validation.
