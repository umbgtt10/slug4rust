// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust_cli::system::ports::unable::Unable;

#[test]
fn to_string_of_a_run_not_measured_names_the_profile_and_its_status() {
    // Arrange
    let unable = Unable::NotMeasured {
        profile: String::from("reopened"),
        status: String::from("scope `outer` is opened inside itself"),
    };

    // Act
    let text = unable.to_string();

    // Assert
    assert_eq!(
        text,
        "profile reopened could not be measured: scope `outer` is opened inside itself"
    );
}

#[test]
fn to_string_of_each_failure_says_what_could_not_be_done() {
    // Arrange
    let failures = [
        Unable::NoProfileTarget,
        Unable::SeveralProfileTargets(vec![String::from("a"), String::from("b")]),
        Unable::NotAProfileTarget(String::from("tools")),
        Unable::NoValgrind(String::from("No such file or directory")),
        Unable::NoProfileExecutable(String::from("measured")),
        Unable::NoStaticTarget(String::from("x86_64-apple-darwin")),
        Unable::NoWorkDirectory {
            path: String::from("target/slug4rust/measured"),
            reason: String::from("permission denied"),
        },
        Unable::NotCopied {
            path: String::from("target/slug4rust/measured/slug"),
            reason: String::from("No space left on device"),
        },
        Unable::NotWritten(String::from("target/slug4rust/measured/loop.log")),
        Unable::NoCpuClass(String::from("loop")),
        Unable::UnreadableCosts {
            profile: String::from("loop"),
            reason: String::from("its events name no `Ir`"),
        },
        Unable::NotJoined {
            profile: String::from("loop"),
            reason: String::from("scope `work` has no trampoline"),
        },
        Unable::Nondeterministic {
            profile: String::from("loop"),
            figures: vec![
                String::from("instructions"),
                String::from("scopes.work.instructions"),
            ],
        },
        Unable::Launch {
            program: String::from("cargo"),
            reason: String::from("not found"),
        },
        Unable::Failed {
            command: String::from("cargo build"),
            code: Some(101),
        },
        Unable::Failed {
            command: String::from("cargo build"),
            code: None,
        },
        Unable::UnreadableMetadata(String::from("expected value")),
        Unable::NoHostTriple,
        Unable::UnreadableReport(String::from("missing field `profiles`")),
        Unable::UnreadableBudget {
            path: String::from("slug4rust-budget.json"),
            reason: String::from("unknown version 2"),
        },
        Unable::UnwritableBudget {
            path: String::from("slug4rust-budget.json"),
            reason: String::from("permission denied"),
        },
    ];

    // Act
    let texts: Vec<String> = failures.iter().map(ToString::to_string).collect();

    // Assert
    assert_eq!(
        texts,
        vec![
            "no package of the workspace has a test target named slug",
            "several packages have a test target named slug -- name one with --package: a, b",
            "package tools has no test target named slug",
            "Valgrind counts the instructions and could not be run: No such file or directory -- install it, on Debian or Ubuntu with sudo apt install valgrind",
            "cargo built no executable for the slug test target of package measured",
            "the profiles are counted as a static musl build, and host x86_64-apple-darwin has no linux-musl twin to build one for",
            "the work directory target/slug4rust/measured could not be made: permission denied",
            "the profile target could not be copied to target/slug4rust/measured/slug: No space left on device",
            "the run wrote no target/slug4rust/measured/loop.log",
            "Valgrind's log for profile loop names no CPU class: it has no `Arch and hwcaps` line",
            "Callgrind's output for profile loop could not be read: its events name no `Ir`",
            "profile loop's figures could not be made: scope `work` has no trampoline",
            "profile loop counted differently on two runs, in instructions, scopes.work.instructions: it is not deterministic",
            "could not start cargo: not found",
            "cargo build failed with exit code 101",
            "cargo build was ended by a signal",
            "cargo metadata could not be read: expected value",
            "rustc -vV named no host",
            "the report could not be read: missing field `profiles`",
            "the budget slug4rust-budget.json could not be read: unknown version 2",
            "the budget slug4rust-budget.json could not be written: permission denied",
        ]
    );
}
