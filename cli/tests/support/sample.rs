// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::report::mapped_scope::MappedScope;
use slug4rust::report::scope_map::ScopeMap;
use slug4rust::report::scope_map_json::ScopeMapJson;
use std::path::Path;

pub const CPU_CLASS: &str =
    "amd64-cx16-lzcnt-rdtscp-sse3-ssse3-avx-avx2-bmi-f16c-rdrand-rdseed-fma";
pub const EXECUTABLE: &str = "/w/target/slug4rust/build/release/deps/slug-0123abcd";
const PROFILE_TRAMPOLINE: &str =
    "_RNvMNtNtCs0_9slug4rust6scopes11trampolinesNtB2_11Trampolines18profile_trampoline";
pub const RUSTC: &str = "rustc 1.99.1 (8c2f8ad91 2026-08-27)\nbinary: rustc\ncommit-hash: 8c2f8ad91\nhost: x86_64-unknown-linux-gnu\nrelease: 1.99.1\n";
const SCOPE_TRAMPOLINE: &str =
    "_RINvMNtNtCs0_9slug4rust6scopes11trampolinesNtB3_11Trampolines16scope_trampolineKj0_EB7_";
pub const STATIC_TRIPLE: &str = "x86_64-unknown-linux-musl";
pub const TOOLCHAIN: &str = "rustc 1.99.1 (8c2f8ad91 2026-08-27)";
pub const TRIPLE: &str = "x86_64-unknown-linux-gnu";
pub const VALGRIND: &str = "valgrind-3.26.0";

// A budget of the profile `loop` under this machine's triple and class: its
// scope `work` counted `work` instructions, outside it 1,000.
pub fn budget(work: u64, toolchain: &str) -> String {
    format!(
        r#"{{"slug4rust":"budget","version":1,"targets":{{"{STATIC_TRIPLE}":{{"{CPU_CLASS}":{{"loop":{{"toolchain":"{toolchain}","valgrind":"{VALGRIND}","figures":{{"instructions":{},"scopes.(outside scopes).instructions":1000,"scopes.work.instructions":{work},"scopes.work.own_instructions":{work}}}}}}}}}}}}}"#,
        1_000 + work
    )
}

// Where the subcommand looks for the budget of the workspace at /w, joined as
// this platform joins a path.
pub fn budget_path() -> String {
    Path::new("/w")
        .join("slug4rust-budget.json")
        .to_string_lossy()
        .into_owned()
}

// cargo's messages for a build of the profile target: a library, then the
// `slug` test with its executable.
pub fn build_messages() -> String {
    format!(
        concat!(
            r#"{{"reason":"compiler-artifact","target":{{"name":"measured","kind":["lib"]}},"executable":null}}"#,
            "\n",
            r#"{{"reason":"compiler-artifact","target":{{"name":"slug","kind":["test"]}},"executable":"{}"}}"#,
            "\n",
            r#"{{"reason":"build-finished","success":true}}"#,
            "\n"
        ),
        EXECUTABLE
    )
}

// Callgrind's output for a profile whose scope `work`, in slot 0, executes
// `work` instructions and whose trampoline executes `outside` more.
pub fn callgrind(outside: u64, work: u64) -> String {
    format!(
        "# callgrind format\nversion: 1\ncreator: callgrind-3.26.0\npositions: line\nevents: Ir\n\nfn=main\n0 10\ncfn={PROFILE_TRAMPOLINE}\ncalls=1 0\n0 {}\n\nfn={PROFILE_TRAMPOLINE}\n0 {outside}\ncfn={SCOPE_TRAMPOLINE}\ncalls=1 0\n0 {work}\n\nfn={SCOPE_TRAMPOLINE}\n0 {work}\n",
        outside + work
    )
}

// The files a run of the profile `name` under Valgrind leaves: its scope map,
// Callgrind's output and Valgrind's log.
pub fn counted(name: &str, work: u64) -> Vec<(String, String)> {
    vec![
        (work_path(&format!("{name}.json")), maps(&[(name, None)])),
        (
            work_path(&format!("{name}.callgrind")),
            callgrind(1_000, work),
        ),
        (work_path(&format!("{name}.log")), log()),
    ]
}

// Valgrind's verbose log, naming this machine's CPU class.
pub fn log() -> String {
    format!(
        "==7== Callgrind, a call-graph generating cache profiler\n==7== Command: {EXECUTABLE}\n--7-- Valgrind options:\n--7--    -v\n--7-- Arch and hwcaps: AMD64, LittleEndian, {CPU_CLASS}\n--7-- Page sizes: currently 4096, max supported 4096\n"
    )
}

// The scope maps a profile target writes: one per profile, each with one scope
// `work`, and a failure where one is given.
pub fn maps(profiles: &[(&str, Option<&str>)]) -> String {
    let maps: Vec<ScopeMap> = profiles
        .iter()
        .map(|(name, failure)| ScopeMap {
            profile: String::from(*name),
            seed: 2026,
            failure: failure.map(String::from),
            scopes: vec![MappedScope {
                name: String::from("work"),
                number: None,
                parent: None,
            }],
        })
        .collect();
    ScopeMapJson::write(&maps)
}

pub fn metadata(packages: &[(&str, bool)]) -> String {
    let packages: Vec<String> = packages
        .iter()
        .map(|(name, profiled)| {
            let test = if *profiled {
                r#",{"name":"slug","kind":["test"]}"#
            } else {
                ""
            };
            format!(r#"{{"name":"{name}","targets":[{{"name":"{name}","kind":["lib"]}}{test}]}}"#)
        })
        .collect();
    format!(
        r#"{{"packages":[{}],"workspace_root":"/w","target_directory":"/w/target","version":1}}"#,
        packages.join(",")
    )
}

// A file in the measured package's work directory, joined as this platform
// joins a path.
pub fn work_path(file: &str) -> String {
    Path::new("/w/target")
        .join("slug4rust")
        .join("measured")
        .join(file)
        .to_string_lossy()
        .into_owned()
}
