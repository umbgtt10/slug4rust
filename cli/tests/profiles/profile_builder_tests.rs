// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::fake_command_runner::FakeCommandRunner;
use crate::support::fake_file_store::FakeFileStore;
use crate::support::sample::EXECUTABLE;
use crate::support::sample::build_messages;
use slug4rust_cli::profiles::profile_builder::ProfileBuilder;
use slug4rust_cli::profiles::profile_target::ProfileTarget;
use slug4rust_cli::profiles::work_paths::WorkPaths;
use slug4rust_cli::system::ports::invocation::Invocation;
use slug4rust_cli::system::ports::unable::Unable;

const MUSL: &str = "x86_64-unknown-linux-musl";

fn target() -> ProfileTarget {
    ProfileTarget {
        package: String::from("measured"),
        workspace_root: String::from("/w"),
        target_directory: String::from("/w/target"),
    }
}

#[test]
fn build_of_a_profile_target_is_its_slug_executable() {
    // Arrange
    let store = FakeFileStore::new();
    let runner =
        FakeCommandRunner::new(&store).answering("cargo build", Some(0), &build_messages());

    // Act
    let built = ProfileBuilder::new(&runner).build(&target(), &WorkPaths::new(&target()), MUSL);

    // Assert
    assert_eq!(built, Ok(String::from(EXECUTABLE)));
}

#[test]
fn build_runs_cargo_for_the_static_triple_with_the_project_s_own_flags_into_a_target_directory_of_its_own()
 {
    // Arrange
    let store = FakeFileStore::new();
    let runner =
        FakeCommandRunner::new(&store).answering("cargo build", Some(0), &build_messages());
    let paths = WorkPaths::new(&target());

    // Act
    let _ = ProfileBuilder::new(&runner).build(&target(), &paths, MUSL);

    // Assert
    assert_eq!(
        runner.calls(),
        vec![Invocation {
            program: String::from("cargo"),
            arguments: [
                "build",
                "--release",
                "--package",
                "measured",
                "--test",
                "slug",
                "--target",
                MUSL,
                "--target-dir",
                &paths.build(),
                "--message-format=json-render-diagnostics",
            ]
            .map(String::from)
            .to_vec(),
            directory: Some(String::from("/w")),
            environment: vec![(
                String::from("CARGO_PROFILE_RELEASE_STRIP"),
                String::from("none"),
            )],
            shows_errors: true,
            clears_environment: false,
        }]
    );
}

#[test]
fn build_that_fails_is_unable() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = FakeCommandRunner::new(&store).answering("cargo build", Some(101), "");

    // Act
    let built = ProfileBuilder::new(&runner).build(&target(), &WorkPaths::new(&target()), MUSL);

    // Assert
    assert_eq!(
        built,
        Err(Unable::Failed {
            command: String::from(
                "cargo build --release --package measured --test slug --target x86_64-unknown-linux-musl"
            ),
            code: Some(101),
        })
    );
}

#[test]
fn build_that_names_no_slug_executable_is_unable() {
    // Arrange
    let store = FakeFileStore::new();
    let messages = build_messages().replace(r#""name":"slug""#, r#""name":"other""#);
    let runner = FakeCommandRunner::new(&store).answering("cargo build", Some(0), &messages);

    // Act
    let built = ProfileBuilder::new(&runner).build(&target(), &WorkPaths::new(&target()), MUSL);

    // Assert
    assert_eq!(
        built,
        Err(Unable::NoProfileExecutable(String::from("measured")))
    );
}
