// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use validation::budget_copy::BudgetCopy;
use validation::subcommand_run::SubcommandRun;

fn check(budget: &BudgetCopy) -> SubcommandRun {
    SubcommandRun::in_fixture(&["check", "--budget", &budget.path()])
}

#[test]
fn in_broken_check_of_a_profile_counting_differently_twice_exits_2() {
    // Arrange
    let budget = BudgetCopy::absent();

    // Act
    let run = SubcommandRun::in_broken(&[
        "check",
        "--profile",
        "wandering",
        "--budget",
        &budget.path(),
    ]);

    // Assert
    assert_eq!(run.exit_code(), Some(2), "{}", run.stderr());
    assert!(
        run.stderr().ends_with(
            "slug4rust: profile wandering counted differently on two runs, in instructions, scopes.work.instructions, scopes.work.own_instructions: it is not deterministic\n"
        ),
        "{}",
        run.stderr()
    );
}

#[test]
fn in_broken_report_of_a_scope_opened_inside_itself_exits_2_naming_it() {
    // Arrange & Act
    let run = SubcommandRun::in_broken(&["report"]);

    // Assert
    assert_eq!(run.exit_code(), Some(2), "{}", run.stderr());
    assert!(
        run.stderr().ends_with(
            "slug4rust: profile reopened could not be measured: scope `outer` is opened inside itself, which Callgrind would count twice\n"
        ),
        "{}",
        run.stderr()
    );
}

// A project's own configuration sets the flag its profile target cannot
// compile without: the subcommand builds with the project's flags, not its
// own in their place.
#[test]
fn in_configured_report_builds_with_the_project_s_own_rustflags() {
    // Arrange & Act
    let run = SubcommandRun::in_configured(&["report", "--format", "json"]);

    // Assert
    assert_eq!(run.exit_code(), Some(0), "{}", run.stderr());
    assert!(
        run.figure("configured", "scopes.work.instructions")
            .is_some(),
        "{}",
        run.stdout()
    );
}

#[test]
fn in_fixture_check_against_the_budget_just_recorded_exits_0() {
    // Arrange
    let budget = BudgetCopy::recorded();

    // Act
    let run = check(&budget);

    // Assert
    assert_eq!(run.exit_code(), Some(0), "{}", run.stderr());
    assert!(
        run.stdout().ends_with(
            "\n24 within, 0 gains, 0 over, 0 unbudgeted, 0 missing, 0 toolchain moved\n"
        ),
        "{}",
        run.stdout()
    );
}

#[test]
fn in_fixture_check_of_a_budget_lacking_a_profile_exits_1_unbudgeted() {
    // Arrange
    let budget = BudgetCopy::recorded().without_profile("empty");

    // Act
    let run = check(&budget);

    // Assert
    assert_eq!(run.exit_code(), Some(1), "{}", run.stderr());
    assert!(
        run.stdout().contains(", 2 unbudgeted, "),
        "{}",
        run.stdout()
    );
}

#[test]
fn in_fixture_check_of_a_budget_with_a_profile_not_measured_exits_1_missing() {
    // Arrange
    let budget = BudgetCopy::recorded().with_profile_copied("empty", "gone");

    // Act
    let run = check(&budget);

    // Assert
    assert_eq!(run.exit_code(), Some(1), "{}", run.stderr());
    assert!(run.stdout().contains(", 2 missing, "), "{}", run.stdout());
}

#[test]
fn in_fixture_check_of_a_figure_lowered_by_one_exits_1_over() {
    // Arrange
    let recorded = BudgetCopy::recorded();
    let figure = recorded
        .figure("loop", "scopes.work.instructions")
        .expect("the figure is recorded");
    let budget = recorded.with_figure("loop", "scopes.work.instructions", Some(figure - 1));

    // Act
    let run = check(&budget);

    // Assert
    assert_eq!(run.exit_code(), Some(1), "{}", run.stderr());
    assert!(
        run.stdout().lines().any(|line| line.split_whitespace().eq([
            "scopes.work.instructions",
            &(figure - 1).to_string(),
            &figure.to_string(),
            "+1",
            "over"
        ])),
        "{}",
        run.stdout()
    );
}

#[test]
fn in_fixture_check_of_a_figure_raised_by_one_exits_0_with_a_gain() {
    // Arrange
    let recorded = BudgetCopy::recorded();
    let figure = recorded
        .figure("nested", "scopes.inner.own_instructions")
        .expect("the figure is recorded");
    let budget = recorded.with_figure("nested", "scopes.inner.own_instructions", Some(figure + 1));

    // Act
    let run = check(&budget);

    // Assert
    assert_eq!(run.exit_code(), Some(0), "{}", run.stderr());
    assert!(run.stdout().contains(", 1 gain, "), "{}", run.stdout());
}

#[test]
fn in_fixture_check_under_another_toolchain_exits_1_toolchain_moved() {
    // Arrange
    let budget = BudgetCopy::recorded().with_toolchain("rustc 1.0.0 (a28077b28 2015-05-13)");

    // Act
    let run = check(&budget);

    // Assert
    assert_eq!(run.exit_code(), Some(1), "{}", run.stderr());
    assert!(
        run.stdout().ends_with(
            "\n0 within, 0 gains, 0 over, 0 unbudgeted, 0 missing, 24 toolchain moved\n\
             the toolchain or Valgrind moved since the budget was recorded; record it again: cargo slug4rust record\n"
        ),
        "{}",
        run.stdout()
    );
}

#[test]
fn in_fixture_check_with_a_budget_that_cannot_be_read_exits_2() {
    // Arrange
    let budget = BudgetCopy::recorded().corrupted();

    // Act
    let run = check(&budget);

    // Assert
    assert_eq!(run.exit_code(), Some(2), "{}", run.stderr());
    assert!(
        run.stderr().starts_with(&format!(
            "slug4rust: the budget {} could not be read: ",
            budget.path()
        )),
        "{}",
        run.stderr()
    );
}

// The stack a program starts on holds its environment, and where it starts
// decides how a buffer on it aligns: counted under any environment, `aligned`
// executes what it executes under none.
#[test]
fn in_fixture_padded_report_counts_what_an_unpadded_one_does() {
    // Arrange
    let unpadded =
        SubcommandRun::in_fixture(&["report", "--profile", "aligned", "--format", "json"]);

    // Act
    let padded: Vec<SubcommandRun> = [16, 48, 80]
        .map(|padding| {
            SubcommandRun::in_fixture_padded(
                &["report", "--profile", "aligned", "--format", "json"],
                padding,
            )
        })
        .into_iter()
        .collect();

    // Assert
    let copy = |run: &SubcommandRun| run.figure("aligned", "scopes.align.instructions");
    assert!(copy(&unpadded).is_some(), "{}", unpadded.stderr());
    assert_eq!(
        padded.iter().map(copy).collect::<Vec<Option<u64>>>(),
        vec![copy(&unpadded); 3]
    );
}

#[test]
fn in_fixture_record_of_a_new_budget_writes_it() {
    // Arrange
    let budget = BudgetCopy::absent();

    // Act
    let run = SubcommandRun::in_fixture(&["record", "--budget", &budget.path()]);

    // Assert
    assert_eq!(run.exit_code(), Some(0), "{}", run.stderr());
    assert!(budget.figure("loop", "instructions").is_some());
    assert!(
        run.stdout()
            .ends_with(&format!("recorded {}\n", budget.path())),
        "{}",
        run.stdout()
    );
}

#[test]
fn in_fixture_report_counts_what_the_profiles_are_built_to_have() {
    // Arrange & Act
    let run = SubcommandRun::in_fixture(&["report", "--format", "json"]);

    // Assert
    assert_eq!(run.exit_code(), Some(0), "{}", run.stderr());
    let figure = |profile: &str, path: &str| {
        run.figure(profile, path)
            .unwrap_or_else(|| panic!("{profile} has {path}: {}", run.stdout()))
    };
    assert_eq!(
        figure("empty", "instructions"),
        figure("empty", "scopes.(outside scopes).instructions")
    );
    assert_eq!(
        figure("nested", "scopes.outer.instructions"),
        figure("nested", "scopes.outer.own_instructions")
            + figure("nested", "scopes.inner.instructions")
    );
    assert_eq!(
        figure("nested", "instructions"),
        figure("nested", "scopes.(outside scopes).instructions")
            + figure("nested", "scopes.outer.instructions")
    );
    assert_eq!(
        figure("numbered", "scopes.node 3.instructions")
            - figure("numbered", "scopes.node 2.instructions"),
        figure("numbered", "scopes.node 2.instructions")
            - figure("numbered", "scopes.node 1.instructions")
    );
    assert!(figure("loop", "scopes.work.instructions") > 1_000);
}

#[test]
fn without_valgrind_report_exits_2_naming_it() {
    // Arrange & Act
    let run = SubcommandRun::without_valgrind(&["report"]);

    // Assert
    assert_eq!(run.exit_code(), Some(2), "{}", run.stderr());
    assert!(
        run.stderr()
            .starts_with("slug4rust: Valgrind counts the instructions and could not be run: "),
        "{}",
        run.stderr()
    );
}
