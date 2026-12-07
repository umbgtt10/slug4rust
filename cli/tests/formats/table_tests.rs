// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::budget::check_outcome::CheckOutcome;
use slug4rust::budget::conditions::Conditions;
use slug4rust::budget::figure_verdict::FigureVerdict;
use slug4rust::budget::measured_profile::MeasuredProfile;
use slug4rust::budget::measuring_target::MeasuringTarget;
use slug4rust::budget::profile_check::ProfileCheck;
use slug4rust::budget::verdict::Verdict;
use slug4rust::figures::figure::Figure;
use slug4rust_cli::formats::table::Table;
use slug4rust_cli::profiles::measurement::Measurement;

fn conditions() -> Conditions {
    Conditions {
        toolchain: String::from("rustc 1.100.1 (e5efc3ed1 2026-11-20)"),
        valgrind: String::from("valgrind-3.26.0"),
    }
}

fn figure(path: &str, value: u64) -> Figure {
    Figure {
        path: String::from(path),
        value,
    }
}

fn outcome() -> CheckOutcome {
    CheckOutcome {
        target: target(),
        profiles: vec![ProfileCheck {
            name: String::from("idle"),
            figures: vec![
                verdict("instructions", Some(3), Some(3), Verdict::Within),
                verdict("scopes.a.instructions", Some(100), Some(99), Verdict::Gain),
                verdict(
                    "scopes.node 1.instructions",
                    Some(10),
                    Some(12),
                    Verdict::Over,
                ),
                verdict(
                    "scopes.new.instructions",
                    None,
                    Some(5),
                    Verdict::Unbudgeted,
                ),
                verdict("scopes.gone.instructions", Some(4), None, Verdict::Missing),
            ],
        }],
    }
}

fn target() -> MeasuringTarget {
    MeasuringTarget {
        triple: String::from("x86_64-unknown-linux-gnu"),
        cpu_class: String::from("amd64-cx16-sse3"),
    }
}

fn verdict(
    path: &str,
    budget: Option<u64>,
    measured: Option<u64>,
    verdict: Verdict,
) -> FigureVerdict {
    FigureVerdict {
        path: String::from(path),
        budget,
        measured,
        allowed: budget,
        verdict,
    }
}

#[test]
fn check_of_one_figure_in_each_verdict_is_the_documented_table() {
    // Arrange
    let outcome = outcome();

    // Act
    let text = Table::check(&outcome);

    // Assert
    assert_eq!(
        text,
        "target x86_64-unknown-linux-gnu, CPU class amd64-cx16-sse3\n\
         \n\
         profile idle\n\
         \x20 path                        budget  measured  difference  verdict\n\
         \x20 instructions                     3         3           0  within\n\
         \x20 scopes.a.instructions          100        99          -1  gain\n\
         \x20 scopes.node 1.instructions      10        12          +2  over\n\
         \x20 scopes.new.instructions          -         5           -  unbudgeted\n\
         \x20 scopes.gone.instructions         4         -           -  missing\n\
         \n\
         1 within, 1 gain, 1 over, 1 unbudgeted, 1 missing, 0 toolchain moved\n\
         a gain is kept by recording it: cargo slug4rust record\n"
    );
}

#[test]
fn check_whose_toolchain_moved_asks_for_a_record() {
    // Arrange
    let mut outcome = outcome();
    outcome.profiles[0].figures = vec![verdict(
        "instructions",
        Some(3),
        Some(4),
        Verdict::ToolchainMoved,
    )];

    // Act
    let text = Table::check(&outcome);

    // Assert
    assert!(
        text.ends_with(
            "\n0 within, 0 gains, 0 over, 0 unbudgeted, 0 missing, 1 toolchain moved\n\
             the toolchain or Valgrind moved since the budget was recorded; record it again: cargo slug4rust record\n"
        ),
        "{text}"
    );
}

#[test]
fn check_with_no_gain_gives_no_hint_to_record() {
    // Arrange
    let mut outcome = outcome();
    outcome.profiles[0].figures.truncate(1);

    // Act
    let text = Table::check(&outcome);

    // Assert
    assert!(
        text.ends_with("\n1 within, 0 gains, 0 over, 0 unbudgeted, 0 missing, 0 toolchain moved\n"),
        "{text}"
    );
}

#[test]
fn report_lists_the_conditions_and_each_profile_s_figures() {
    // Arrange
    let measurement = Measurement {
        target: target(),
        conditions: conditions(),
        profiles: vec![MeasuredProfile {
            name: String::from("loop"),
            figures: vec![
                figure("instructions", 5_000),
                figure("scopes.work.instructions", 4_000),
            ],
            conditions: conditions(),
        }],
    };

    // Act
    let text = Table::report(&measurement);

    // Assert
    assert_eq!(
        text,
        "target x86_64-unknown-linux-gnu, CPU class amd64-cx16-sse3\n\
         rustc 1.100.1 (e5efc3ed1 2026-11-20), valgrind-3.26.0\n\
         \n\
         profile loop\n\
         \x20 instructions              5000\n\
         \x20 scopes.work.instructions  4000\n"
    );
}
