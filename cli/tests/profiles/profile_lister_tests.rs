// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::fake_command_runner::FakeCommandRunner;
use crate::support::fake_file_store::FakeFileStore;
use crate::support::sample::EXECUTABLE;
use crate::support::sample::maps;
use crate::support::sample::work_path;
use slug4rust_cli::profiles::profile_lister::ProfileLister;
use slug4rust_cli::profiles::profile_target::ProfileTarget;
use slug4rust_cli::profiles::work_paths::WorkPaths;
use slug4rust_cli::system::ports::invocation::Invocation;
use slug4rust_cli::system::ports::unable::Unable;

fn paths() -> WorkPaths {
    WorkPaths::new(&ProfileTarget {
        package: String::from("measured"),
        workspace_root: String::from("/w"),
        target_directory: String::from("/w/target"),
    })
}

fn profiles(text: &str) -> Vec<(String, String)> {
    vec![(work_path("profiles.json"), String::from(text))]
}

#[test]
fn list_of_a_profile_target_is_the_profiles_its_run_mapped() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = FakeCommandRunner::new(&store)
        .answering(EXECUTABLE, Some(0), "")
        .writing(
            EXECUTABLE,
            &profiles(&maps(&[("loop", None), ("nested", None)])),
        );

    // Act
    let listed = ProfileLister::new(&runner, &store).list(&paths(), EXECUTABLE, None);

    // Assert
    assert_eq!(
        listed,
        Ok(vec![String::from("loop"), String::from("nested")])
    );
}

#[test]
fn list_of_a_run_that_failed_is_unable_naming_the_profile() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = FakeCommandRunner::new(&store)
        .answering(EXECUTABLE, Some(2), "")
        .writing(
            EXECUTABLE,
            &profiles(&maps(&[
                ("loop", None),
                ("reopened", Some("scope `outer` reopened")),
            ])),
        );

    // Act
    let listed = ProfileLister::new(&runner, &store).list(&paths(), EXECUTABLE, None);

    // Assert
    assert_eq!(
        listed,
        Err(Unable::NotMeasured {
            profile: String::from("reopened"),
            status: String::from("scope `outer` reopened"),
        })
    );
}

#[test]
fn list_of_one_profile_runs_it_alone_natively_in_the_workspace() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = FakeCommandRunner::new(&store)
        .answering(EXECUTABLE, Some(0), "")
        .writing(EXECUTABLE, &profiles(&maps(&[("loop", None)])));

    // Act
    let _ = ProfileLister::new(&runner, &store).list(&paths(), EXECUTABLE, Some("loop"));

    // Assert
    assert_eq!(
        runner.calls(),
        vec![Invocation {
            program: String::from(EXECUTABLE),
            arguments: Vec::new(),
            directory: Some(String::from("/w")),
            environment: vec![
                (String::from("SLUG4RUST_REPORT"), work_path("profiles.json")),
                (String::from("SLUG4RUST_PROFILE"), String::from("loop")),
            ],
            shows_errors: true,
            clears_environment: false,
        }]
    );
}

#[test]
fn list_when_the_target_fails_without_a_map_is_unable() {
    // Arrange
    let store = FakeFileStore::new().with(&work_path("profiles.json"), &maps(&[("loop", None)]));
    let runner = FakeCommandRunner::new(&store).answering(EXECUTABLE, Some(2), "");

    // Act
    let listed = ProfileLister::new(&runner, &store).list(&paths(), EXECUTABLE, Some("lop"));

    // Assert
    assert_eq!(
        listed,
        Err(Unable::Failed {
            command: String::from(EXECUTABLE),
            code: Some(2),
        })
    );
}
