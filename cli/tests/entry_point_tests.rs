// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::fake_command_runner::FakeCommandRunner;
use crate::support::fake_file_store::FakeFileStore;
use crate::support::sample::EXECUTABLE;
use crate::support::sample::RUSTC;
use crate::support::sample::TOOLCHAIN;
use crate::support::sample::VALGRIND;
use crate::support::sample::budget;
use crate::support::sample::budget_path;
use crate::support::sample::build_messages;
use crate::support::sample::counted;
use crate::support::sample::maps;
use crate::support::sample::metadata;
use crate::support::sample::work_path;
use slug4rust_cli::command_line::action::Action;
use slug4rust_cli::command_line::command::Command;
use slug4rust_cli::command_line::output_format::OutputFormat;
use slug4rust_cli::entry_point::EntryPoint;
use slug4rust_cli::formats::budget_file::BudgetFile;

const fn command(action: Action, format: OutputFormat) -> Command {
    Command {
        action,
        package: None,
        profile: None,
        format,
        budget: None,
    }
}

// A workspace with one profile target, whose one profile `loop` counts each
// of `works` instructions in its scope, one run after another.
fn runner<'a>(store: &'a FakeFileStore, works: &[u64]) -> FakeCommandRunner<'a> {
    workspace(
        store,
        &metadata(&[("measured", true)]),
        (0, &maps(&[("loop", None)])),
        works,
    )
}

// A workspace of the packages `packages` describes, whose native run exits
// with `listed`'s code having written its maps, and whose profile `loop` then
// counts each of `works` instructions in its scope, one run after another.
fn workspace<'a>(
    store: &'a FakeFileStore,
    packages: &str,
    listed: (i32, &str),
    works: &[u64],
) -> FakeCommandRunner<'a> {
    let (code, mapped) = listed;
    let runner = FakeCommandRunner::new(store)
        .answering("cargo metadata", Some(0), packages)
        .answering("valgrind --version", Some(0), &format!("{VALGRIND}\n"))
        .answering("rustc -vV", Some(0), RUSTC)
        .answering("cargo build", Some(0), &build_messages())
        .answering(EXECUTABLE, Some(code), "")
        .writing(
            EXECUTABLE,
            &[(work_path("profiles.json"), String::from(mapped))],
        )
        .answering("valgrind -v", Some(0), "");
    works.iter().fold(runner, |runner, work| {
        runner.writing("valgrind -v", &counted("loop", *work))
    })
}

#[test]
fn run_of_check_in_json_prints_one_document() {
    // Arrange
    let store = FakeFileStore::new().with(&budget_path(), &budget(4_000, TOOLCHAIN));
    let runner = runner(&store, &[4_000]);

    // Act
    let outcome = EntryPoint::new(&runner, &store).run(&command(Action::Check, OutputFormat::Json));

    // Assert
    assert_eq!(outcome.exit_code, 0);
    assert!(
        outcome.stdout.starts_with(
            r#"{"slug4rust":"check","version":1,"target":{"triple":"x86_64-unknown-linux-musl","#
        ),
        "{}",
        outcome.stdout
    );
    assert_eq!(outcome.stdout.lines().count(), 1);
}

#[test]
fn run_of_check_over_budget_exits_1() {
    // Arrange
    let store = FakeFileStore::new().with(&budget_path(), &budget(3_999, TOOLCHAIN));
    let runner = runner(&store, &[4_000]);

    // Act
    let outcome =
        EntryPoint::new(&runner, &store).run(&command(Action::Check, OutputFormat::Table));

    // Assert
    assert_eq!(outcome.exit_code, 1);
    assert!(
        outcome
            .stdout
            .contains("1 within, 0 gains, 3 over, 0 unbudgeted, 0 missing, 0 toolchain moved"),
        "{}",
        outcome.stdout
    );
}

#[test]
fn run_of_check_under_another_toolchain_exits_1_asking_for_a_record() {
    // Arrange
    let store = FakeFileStore::new().with(
        &budget_path(),
        &budget(4_000, "rustc 1.98.0 (17067e9ac 2026-07-09)"),
    );
    let runner = runner(&store, &[4_000]);

    // Act
    let outcome =
        EntryPoint::new(&runner, &store).run(&command(Action::Check, OutputFormat::Table));

    // Assert
    assert_eq!(outcome.exit_code, 1);
    assert!(
        outcome
            .stdout
            .contains("0 within, 0 gains, 0 over, 0 unbudgeted, 0 missing, 4 toolchain moved"),
        "{}",
        outcome.stdout
    );
}

#[test]
fn run_of_check_whose_profile_counts_differently_twice_exits_2() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = runner(&store, &[4_000, 4_100]);

    // Act
    let outcome =
        EntryPoint::new(&runner, &store).run(&command(Action::Check, OutputFormat::Table));

    // Assert
    assert_eq!(outcome.exit_code, 2);
    assert_eq!(
        outcome.stderr,
        "slug4rust: profile loop counted differently on two runs, in instructions, scopes.work.instructions, scopes.work.own_instructions: it is not deterministic\n"
    );
}

#[test]
fn run_of_check_whose_run_failed_exits_2() {
    // Arrange
    let store = FakeFileStore::new().with(&budget_path(), &budget(4_000, TOOLCHAIN));
    let runner = workspace(
        &store,
        &metadata(&[("measured", true)]),
        (
            2,
            &maps(&[("loop", Some("scope `work` is opened inside itself"))]),
        ),
        &[],
    );

    // Act
    let outcome =
        EntryPoint::new(&runner, &store).run(&command(Action::Check, OutputFormat::Table));

    // Assert
    assert_eq!(outcome.exit_code, 2);
    assert_eq!(outcome.stdout, "");
    assert_eq!(
        outcome.stderr,
        "slug4rust: profile loop could not be measured: scope `work` is opened inside itself\n"
    );
}

#[test]
fn run_of_check_with_a_budget_that_cannot_be_read_exits_2() {
    // Arrange
    let store = FakeFileStore::new().with(&budget_path(), "not json");
    let runner = runner(&store, &[4_000]);

    // Act
    let outcome =
        EntryPoint::new(&runner, &store).run(&command(Action::Check, OutputFormat::Table));

    // Assert
    assert_eq!(outcome.exit_code, 2);
    assert!(
        outcome.stderr.starts_with(&format!(
            "slug4rust: the budget {} could not be read: ",
            budget_path()
        )),
        "{}",
        outcome.stderr
    );
}

#[test]
fn run_of_check_with_a_gain_exits_0() {
    // Arrange
    let store = FakeFileStore::new().with(&budget_path(), &budget(4_001, TOOLCHAIN));
    let runner = runner(&store, &[4_000]);

    // Act
    let outcome =
        EntryPoint::new(&runner, &store).run(&command(Action::Check, OutputFormat::Table));

    // Assert
    assert_eq!(outcome.exit_code, 0);
    assert!(
        outcome
            .stdout
            .contains("1 within, 3 gains, 0 over, 0 unbudgeted, 0 missing, 0 toolchain moved"),
        "{}",
        outcome.stdout
    );
}

#[test]
fn run_of_check_with_an_unbudgeted_profile_exits_1() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = runner(&store, &[4_000, 4_000]);

    // Act
    let outcome =
        EntryPoint::new(&runner, &store).run(&command(Action::Check, OutputFormat::Table));

    // Assert
    assert_eq!(outcome.exit_code, 1);
    assert!(
        outcome
            .stdout
            .contains("0 within, 0 gains, 0 over, 4 unbudgeted, 0 missing, 0 toolchain moved"),
        "{}",
        outcome.stdout
    );
}

#[test]
fn run_of_check_within_budget_exits_0() {
    // Arrange
    let store = FakeFileStore::new().with(&budget_path(), &budget(4_000, TOOLCHAIN));
    let runner = runner(&store, &[4_000]);

    // Act
    let outcome =
        EntryPoint::new(&runner, &store).run(&command(Action::Check, OutputFormat::Table));

    // Assert
    assert_eq!(outcome.exit_code, 0);
    assert!(
        outcome
            .stdout
            .contains("4 within, 0 gains, 0 over, 0 unbudgeted, 0 missing, 0 toolchain moved"),
        "{}",
        outcome.stdout
    );
    assert_eq!(outcome.stderr, "");
}

#[test]
fn run_of_record_with_a_budget_that_cannot_be_written_exits_2() {
    // Arrange
    let store = FakeFileStore::new().refusing_writes();
    let runner = runner(&store, &[4_000, 4_000]);

    // Act
    let outcome =
        EntryPoint::new(&runner, &store).run(&command(Action::Record, OutputFormat::Table));

    // Assert
    assert_eq!(outcome.exit_code, 2);
    assert_eq!(
        outcome.stderr,
        format!(
            "slug4rust: the budget {} could not be written: refused by the fake\n",
            budget_path()
        )
    );
}

#[test]
fn run_of_record_writes_the_budget_and_exits_0() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = runner(&store, &[4_000, 4_000]);

    // Act
    let outcome =
        EntryPoint::new(&runner, &store).run(&command(Action::Record, OutputFormat::Table));

    // Assert
    assert_eq!(outcome.exit_code, 0);
    let written = store.file(&budget_path()).expect("the budget is written");
    let expected = BudgetFile::read(&budget_path(), &budget(4_000, TOOLCHAIN)).expect("a budget");
    assert_eq!(BudgetFile::read(&budget_path(), &written), Ok(expected));
    assert!(
        outcome
            .stdout
            .ends_with(&format!("recorded {}\n", budget_path())),
        "{}",
        outcome.stdout
    );
}

#[test]
fn run_of_report_in_json_prints_the_figures_as_one_document() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = runner(&store, &[4_000]);

    // Act
    let outcome =
        EntryPoint::new(&runner, &store).run(&command(Action::Report, OutputFormat::Json));

    // Assert
    assert_eq!(outcome.exit_code, 0);
    assert!(
        outcome.stdout.ends_with(concat!(
            r#""profiles":[{"name":"loop","figures":{"instructions":5000,"#,
            r#""scopes.(outside scopes).instructions":1000,"scopes.work.instructions":4000,"#,
            r#""scopes.work.own_instructions":4000}}]}"#,
            "\n"
        )),
        "{}",
        outcome.stdout
    );
}

#[test]
fn run_of_report_reads_no_budget() {
    // Arrange
    let store = FakeFileStore::new().with(&budget_path(), "not json");
    let runner = runner(&store, &[4_000]);

    // Act
    let outcome =
        EntryPoint::new(&runner, &store).run(&command(Action::Report, OutputFormat::Table));

    // Assert
    assert_eq!(outcome.exit_code, 0);
    assert!(
        outcome.stdout.ends_with(
            "profile loop\n\
             \x20 instructions                          5000\n\
             \x20 scopes.(outside scopes).instructions  1000\n\
             \x20 scopes.work.instructions              4000\n\
             \x20 scopes.work.own_instructions          4000\n"
        ),
        "{}",
        outcome.stdout
    );
}

#[test]
fn run_with_no_profile_target_exits_2() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = workspace(
        &store,
        &metadata(&[("tools", false)]),
        (0, &maps(&[("loop", None)])),
        &[],
    );

    // Act
    let outcome =
        EntryPoint::new(&runner, &store).run(&command(Action::Check, OutputFormat::Table));

    // Assert
    assert_eq!(outcome.exit_code, 2);
    assert_eq!(
        outcome.stderr,
        "slug4rust: no package of the workspace has a test target named slug\n"
    );
}

#[test]
fn run_without_valgrind_exits_2_naming_it() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = FakeCommandRunner::new(&store).answering(
        "cargo metadata",
        Some(0),
        &metadata(&[("measured", true)]),
    );

    // Act
    let outcome =
        EntryPoint::new(&runner, &store).run(&command(Action::Report, OutputFormat::Table));

    // Assert
    assert_eq!(outcome.exit_code, 2);
    assert_eq!(
        outcome.stderr,
        "slug4rust: Valgrind counts the instructions and could not be run: the fake has no answer -- install it, on Debian or Ubuntu with sudo apt install valgrind\n"
    );
}
