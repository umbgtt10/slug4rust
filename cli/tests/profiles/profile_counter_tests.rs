// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::fake_command_runner::FakeCommandRunner;
use crate::support::fake_file_store::FakeFileStore;
use crate::support::sample::CPU_CLASS;
use crate::support::sample::counted;
use crate::support::sample::work_path;
use slug4rust::figures::figure::Figure;
use slug4rust_cli::profiles::counted_profile::CountedProfile;
use slug4rust_cli::profiles::profile_counter::ProfileCounter;
use slug4rust_cli::profiles::profile_target::ProfileTarget;
use slug4rust_cli::profiles::work_paths::WorkPaths;
use slug4rust_cli::system::ports::invocation::Invocation;
use slug4rust_cli::system::ports::unable::Unable;
use std::path::Path;

fn figure(path: &str, value: u64) -> Figure {
    Figure {
        path: String::from(path),
        value,
    }
}

fn paths() -> WorkPaths {
    WorkPaths::new(&ProfileTarget {
        package: String::from("measured"),
        workspace_root: String::from("/w"),
        target_directory: String::from("/w/target"),
    })
}

// The files of a run of `loop`, the one at `path` replaced by `text`.
fn replacing(path: &str, text: &str) -> Vec<(String, String)> {
    counted("loop", 4_000)
        .into_iter()
        .map(|(file, written)| {
            if file == path {
                (file, String::from(text))
            } else {
                (file, written)
            }
        })
        .collect()
}

fn work_directory() -> String {
    Path::new("/w/target")
        .join("slug4rust")
        .join("measured")
        .to_string_lossy()
        .into_owned()
}

#[test]
fn count_of_a_log_naming_no_cpu_class_is_unable() {
    // Arrange
    let store = FakeFileStore::new();
    let log = work_path("loop.log");
    let runner = FakeCommandRunner::new(&store)
        .answering("valgrind -v", Some(0), "")
        .writing("valgrind -v", &replacing(&log, "==7== Callgrind\n"));

    // Act
    let count = ProfileCounter::new(&runner, &store).count(&paths(), "loop");

    // Assert
    assert_eq!(count, Err(Unable::NoCpuClass(String::from("loop"))));
}

#[test]
fn count_of_a_map_whose_scope_was_not_counted_is_unable() {
    // Arrange
    let store = FakeFileStore::new();
    let costs = work_path("loop.callgrind");
    let runner = FakeCommandRunner::new(&store)
        .answering("valgrind -v", Some(0), "")
        .writing(
            "valgrind -v",
            &replacing(&costs, "events: Ir\nfn=_RNvMNtNtCs0_9slug4rust6scopes11trampolinesNtB2_11Trampolines18profile_trampoline\n0 9\n"),
        );

    // Act
    let count = ProfileCounter::new(&runner, &store).count(&paths(), "loop");

    // Assert
    assert_eq!(
        count,
        Err(Unable::NotJoined {
            profile: String::from("loop"),
            reason: String::from("scope `work` has no trampoline in Callgrind's output"),
        })
    );
}

#[test]
fn count_of_a_profile_is_its_figures_and_the_cpu_class_valgrind_named() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = FakeCommandRunner::new(&store)
        .answering("valgrind -v", Some(0), "")
        .writing("valgrind -v", &counted("loop", 4_000));

    // Act
    let count = ProfileCounter::new(&runner, &store).count(&paths(), "loop");

    // Assert
    assert_eq!(
        count,
        Ok(CountedProfile {
            name: String::from("loop"),
            cpu_class: String::from(CPU_CLASS),
            figures: vec![
                figure("instructions", 5_000),
                figure("scopes.(outside scopes).instructions", 1_000),
                figure("scopes.work.instructions", 4_000),
                figure("scopes.work.own_instructions", 4_000),
            ],
        })
    );
}

#[test]
fn count_of_a_run_under_valgrind_that_fails_is_unable() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = FakeCommandRunner::new(&store).answering("valgrind -v", Some(1), "");

    // Act
    let count = ProfileCounter::new(&runner, &store).count(&paths(), "loop");

    // Assert
    assert_eq!(
        count,
        Err(Unable::Failed {
            command: String::from("valgrind --tool=callgrind ./slug (profile loop)"),
            code: Some(1),
        })
    );
}

#[test]
fn count_of_callgrind_output_that_cannot_be_read_is_unable() {
    // Arrange
    let store = FakeFileStore::new();
    let costs = work_path("loop.callgrind");
    let runner = FakeCommandRunner::new(&store)
        .answering("valgrind -v", Some(0), "")
        .writing("valgrind -v", &replacing(&costs, "events: Ir\nfn=f\n0 x\n"));

    // Act
    let count = ProfileCounter::new(&runner, &store).count(&paths(), "loop");

    // Assert
    assert_eq!(
        count,
        Err(Unable::UnreadableCosts {
            profile: String::from("loop"),
            reason: String::from("Callgrind's output has a cost that is not a number at line 3"),
        })
    );
}

#[test]
fn count_removes_what_an_earlier_run_left() {
    // Arrange
    let mut store = FakeFileStore::new();
    for (path, text) in counted("loop", 4_000) {
        store = store.with(&path, &text);
    }
    let runner = FakeCommandRunner::new(&store).answering("valgrind -v", Some(0), "");

    // Act
    let count = ProfileCounter::new(&runner, &store).count(&paths(), "loop");

    // Assert
    assert_eq!(count, Err(Unable::NotWritten(work_path("loop.log"))));
}

#[test]
fn count_runs_the_profile_s_copy_under_callgrind_with_two_variables_alone() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = FakeCommandRunner::new(&store)
        .answering("valgrind -v", Some(0), "")
        .writing("valgrind -v", &counted("loop", 4_000));

    // Act
    let _ = ProfileCounter::new(&runner, &store).count(&paths(), "loop");

    // Assert
    assert_eq!(
        runner.calls(),
        vec![Invocation {
            program: String::from("valgrind"),
            arguments: vec![
                String::from("-v"),
                format!("--log-file={}", work_path("loop.log")),
                String::from("--tool=callgrind"),
                String::from("--demangle=no"),
                String::from("--dump-instr=no"),
                String::from("--compress-strings=no"),
                String::from("--compress-pos=no"),
                format!("--callgrind-out-file={}", work_path("loop.callgrind")),
                String::from("./slug"),
            ],
            directory: Some(work_directory()),
            environment: vec![
                (String::from("SLUG4RUST_PROFILE"), String::from("loop")),
                (String::from("SLUG4RUST_REPORT"), String::from("loop.json")),
            ],
            shows_errors: true,
            clears_environment: true,
        }]
    );
}
