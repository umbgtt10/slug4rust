// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::gates::support::fake_directory_runner::FakeDirectoryRunner;
use crate::gates::support::fake_machine::FakeMachine;
use serge4rust::gates::gate::Gate;
use serge4rust::gates::gate_failure::GateFailure;
use xtask::gates::own_budget_gate::OwnBudgetGate;

fn gate<'a>(runner: &'a FakeDirectoryRunner, machine: &'a FakeMachine) -> OwnBudgetGate<'a> {
    OwnBudgetGate::new(
        runner,
        machine,
        String::from("/repo/Cargo.toml"),
        String::from("/repo/fixture"),
    )
}

#[test]
fn label_off_linux_says_why_it_is_left_out() {
    // Arrange
    let runner = FakeDirectoryRunner::new();
    let machine = FakeMachine::new("macos");

    // Act
    let label = gate(&runner, &machine).label();

    // Assert
    assert_eq!(
        label,
        "Own budget, left out: Valgrind does not run on macos"
    );
}

// A CI runner presents the CPU class the budget was recorded under and runs
// the same Valgrind: on 2026-12-07 GitHub's ubuntu-latest counted every one
// of the fixture's figures as the owner's laptop recorded it.
#[test]
fn label_on_a_ci_runner_names_the_own_budget_gate() {
    // Arrange
    let runner = FakeDirectoryRunner::new();
    let machine = FakeMachine::new("linux").with("CI", "true");

    // Act
    let label = gate(&runner, &machine).label();

    // Assert
    assert_eq!(label, "Own budget");
}

#[test]
fn label_on_linux_outside_ci_names_the_own_budget_gate() {
    // Arrange
    let runner = FakeDirectoryRunner::new();
    let machine = FakeMachine::new("linux").with("CI", "");

    // Act
    let label = gate(&runner, &machine).label();

    // Assert
    assert_eq!(label, "Own budget");
}

#[test]
fn run_checks_the_fixture_in_its_directory_with_the_subcommand_built_from_source() {
    // Arrange
    let runner = FakeDirectoryRunner::new();
    let machine = FakeMachine::new("linux");

    // Act
    let outcome = gate(&runner, &machine).run();

    // Assert
    assert_eq!(outcome, Ok(()));
    assert_eq!(runner.programs(), vec![String::from("cargo")]);
    assert_eq!(runner.directories(), vec![String::from("/repo/fixture")]);
    assert_eq!(
        runner.calls()[0],
        [
            "run",
            "--quiet",
            "--release",
            "--manifest-path",
            "/repo/Cargo.toml",
            "--bin",
            "cargo-slug4rust",
            "--",
            "slug4rust",
            "check",
        ]
        .map(String::from)
        .to_vec()
    );
}

#[test]
fn run_ended_by_a_signal_reports_the_missing_code() {
    // Arrange
    let runner = FakeDirectoryRunner::new().with_streaming_code(None);
    let machine = FakeMachine::new("linux");

    // Act
    let outcome = gate(&runner, &machine).run();

    // Assert
    assert_eq!(outcome, Err(GateFailure::CouldNotRun { exit_code: None }));
}

#[test]
fn run_left_out_runs_nothing() {
    // Arrange
    let runner = FakeDirectoryRunner::new().with_streaming_code(Some(1));
    let machine = FakeMachine::new("windows");

    // Act
    let outcome = gate(&runner, &machine).run();

    // Assert
    assert_eq!(outcome, Ok(()));
    assert_eq!(runner.calls(), Vec::<Vec<String>>::new());
}

#[test]
fn run_over_its_budget_fails_naming_the_budget() {
    // Arrange
    let runner = FakeDirectoryRunner::new().with_streaming_code(Some(1));
    let machine = FakeMachine::new("linux");

    // Act
    let outcome = gate(&runner, &machine).run();

    // Assert
    assert_eq!(
        outcome,
        Err(GateFailure::Own {
            reason: String::from(
                "the fixture's figures moved from /repo/fixture/slug4rust-budget.json"
            )
        })
    );
}

#[test]
fn run_unable_to_measure_could_not_run() {
    // Arrange
    let runner = FakeDirectoryRunner::new().with_streaming_code(Some(2));
    let machine = FakeMachine::new("linux");

    // Act
    let outcome = gate(&runner, &machine).run();

    // Assert
    assert_eq!(
        outcome,
        Err(GateFailure::CouldNotRun { exit_code: Some(2) })
    );
}

#[test]
fn run_whose_cargo_cannot_start_fails_to_launch() {
    // Arrange
    let runner = FakeDirectoryRunner::new().with_launch_failure();
    let machine = FakeMachine::new("linux");

    // Act
    let outcome = gate(&runner, &machine).run();

    // Assert
    assert!(
        matches!(outcome, Err(GateFailure::Launch(_))),
        "{outcome:?}"
    );
}
