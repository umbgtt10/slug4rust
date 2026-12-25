// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::fake_command_runner::FakeCommandRunner;
use crate::support::fake_file_store::FakeFileStore;
use crate::support::sample::CPU_CLASS;
use crate::support::sample::EXECUTABLE;
use crate::support::sample::RUSTC;
use crate::support::sample::STATIC_TRIPLE;
use crate::support::sample::TOOLCHAIN;
use crate::support::sample::VALGRIND;
use crate::support::sample::budget;
use crate::support::sample::build_messages;
use crate::support::sample::counted;
use crate::support::sample::maps;
use crate::support::sample::work_path;
use slug4rust::budget::budget::Budget;
use slug4rust::budget::conditions::Conditions;
use slug4rust::budget::measured_profile::MeasuredProfile;
use slug4rust::budget::measuring_target::MeasuringTarget;
use slug4rust::figures::figure::Figure;
use slug4rust_cli::formats::budget_file::BudgetFile;
use slug4rust_cli::profiles::measurement::Measurement;
use slug4rust_cli::profiles::profile_measurer::ProfileMeasurer;
use slug4rust_cli::profiles::profile_target::ProfileTarget;
use slug4rust_cli::system::ports::unable::Unable;
use std::path::Path;

fn calls_of(runner: &FakeCommandRunner<'_>, program: &str) -> usize {
    runner
        .calls()
        .iter()
        .filter(|call| call.program == program)
        .count()
}

fn conditions() -> Conditions {
    Conditions {
        toolchain: String::from(TOOLCHAIN),
        valgrind: String::from(VALGRIND),
    }
}

fn figure(path: &str, value: u64) -> Figure {
    Figure {
        path: String::from(path),
        value,
    }
}

fn known() -> Budget {
    BudgetFile::read("slug4rust-budget.json", &budget(4_000, TOOLCHAIN)).expect("a budget")
}

fn runner<'a>(store: &'a FakeFileStore, works: &[u64]) -> FakeCommandRunner<'a> {
    let runner = FakeCommandRunner::new(store)
        .answering("valgrind --version", Some(0), &format!("{VALGRIND}\n"))
        .answering("rustc -vV", Some(0), RUSTC)
        .answering("cargo build", Some(0), &build_messages())
        .answering(EXECUTABLE, Some(0), "")
        .writing(
            EXECUTABLE,
            &[(work_path("profiles.json"), maps(&[("loop", None)]))],
        )
        .answering("valgrind -v", Some(0), "");
    works.iter().fold(runner, |runner, work| {
        runner.writing("valgrind -v", &counted("loop", *work))
    })
}

fn target() -> ProfileTarget {
    ProfileTarget {
        package: String::from("measured"),
        workspace_root: String::from("/w"),
        target_directory: String::from("/w/target"),
    }
}

#[test]
fn measure_copies_the_built_profile_target_into_the_work_directory() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = runner(&store, &[4_000]);

    // Act
    let _ = ProfileMeasurer::new(&runner, &store).measure(&target(), None, None);

    // Assert
    assert_eq!(
        store.copies(),
        vec![(String::from(EXECUTABLE), work_path("slug"))]
    );
}

#[test]
fn measure_for_a_report_counts_each_profile_once_under_its_conditions() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = runner(&store, &[4_000]);

    // Act
    let measured = ProfileMeasurer::new(&runner, &store).measure(&target(), None, None);

    // Assert
    assert_eq!(
        measured,
        Ok(Measurement {
            target: MeasuringTarget {
                triple: String::from(STATIC_TRIPLE),
                cpu_class: String::from(CPU_CLASS),
            },
            conditions: conditions(),
            profiles: vec![MeasuredProfile {
                name: String::from("loop"),
                figures: vec![
                    figure("instructions", 5_000),
                    figure("scopes.(outside scopes).instructions", 1_000),
                    figure("scopes.work.instructions", 4_000),
                    figure("scopes.work.own_instructions", 4_000),
                ],
                conditions: conditions(),
            }],
        })
    );
    assert_eq!(calls_of(&runner, "valgrind"), 2);
}

#[test]
fn measure_makes_the_work_directory_first() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = runner(&store, &[4_000]);

    // Act
    let _ = ProfileMeasurer::new(&runner, &store).measure(&target(), None, None);

    // Assert
    assert_eq!(
        store.directories(),
        vec![
            Path::new("/w/target")
                .join("slug4rust")
                .join("measured")
                .to_string_lossy()
                .into_owned()
        ]
    );
}

#[test]
fn measure_of_a_new_profile_counting_differently_twice_is_unable() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = runner(&store, &[4_000, 4_001]);

    // Act
    let measured =
        ProfileMeasurer::new(&runner, &store).measure(&target(), None, Some(&Budget::default()));

    // Assert
    assert_eq!(
        measured,
        Err(Unable::Nondeterministic {
            profile: String::from("loop"),
            figures: vec![
                String::from("instructions"),
                String::from("scopes.work.instructions"),
                String::from("scopes.work.own_instructions"),
            ],
        })
    );
}

#[test]
fn measure_of_a_profile_in_the_budget_counts_it_once() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = runner(&store, &[4_000, 4_000]);

    // Act
    let measured = ProfileMeasurer::new(&runner, &store).measure(&target(), None, Some(&known()));

    // Assert
    assert!(measured.is_ok(), "{measured:?}");
    assert_eq!(calls_of(&runner, "valgrind"), 2);
}

#[test]
fn measure_of_a_profile_new_to_the_budget_counts_it_twice() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = runner(&store, &[4_000, 4_000]);

    // Act
    let measured =
        ProfileMeasurer::new(&runner, &store).measure(&target(), None, Some(&Budget::default()));

    // Assert
    assert!(measured.is_ok(), "{measured:?}");
    assert_eq!(calls_of(&runner, "valgrind"), 3);
}

#[test]
fn measure_without_valgrind_is_unable_before_anything_is_built() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = FakeCommandRunner::new(&store);

    // Act
    let measured = ProfileMeasurer::new(&runner, &store).measure(&target(), None, None);

    // Assert
    assert_eq!(
        measured,
        Err(Unable::NoValgrind(String::from("the fake has no answer")))
    );
    assert_eq!(runner.calls().len(), 1);
}
