// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use core::iter::once;
use slug4rust::budget::budget::Budget;
use slug4rust::budget::conditions::Conditions;
use slug4rust::budget::measured_profile::MeasuredProfile;
use slug4rust::budget::measuring_target::MeasuringTarget;
use slug4rust::budget::profile_budget::ProfileBudget;
use slug4rust::budget::recording::Recording;
use slug4rust::budget::tolerance::Tolerance;
use slug4rust::figures::figure::Figure;

fn budget_of(profiles: &[(&str, ProfileBudget)]) -> Budget {
    let profiles = profiles
        .iter()
        .map(|(name, budget)| (String::from(*name), budget.clone()))
        .collect();
    Budget {
        targets: once((target(), profiles)).collect(),
    }
}

fn conditions(toolchain: &str) -> Conditions {
    Conditions {
        toolchain: String::from(toolchain),
        valgrind: String::from("valgrind-3.26.0"),
    }
}

fn figures(figures: &[(&str, u64)]) -> Vec<Figure> {
    figures
        .iter()
        .map(|(path, value)| Figure {
            path: String::from(*path),
            value: *value,
        })
        .collect()
}

fn measured(name: &str, measured: &[(&str, u64)]) -> MeasuredProfile {
    MeasuredProfile {
        name: String::from(name),
        figures: figures(measured),
        conditions: conditions("1.100.1"),
    }
}

fn profile_budget(figures: &[(&str, u64)], tolerances: &[(&str, Tolerance)]) -> ProfileBudget {
    ProfileBudget {
        figures: figures
            .iter()
            .map(|(path, value)| (String::from(*path), *value))
            .collect(),
        tolerances: tolerances
            .iter()
            .map(|(path, tolerance)| (String::from(*path), *tolerance))
            .collect(),
        conditions: conditions("1.100.1"),
    }
}

fn target() -> MeasuringTarget {
    MeasuringTarget {
        triple: String::from("x86_64-unknown-linux-gnu"),
        cpu_class: String::from(
            "amd64-cx16-lzcnt-rdtscp-sse3-ssse3-avx-avx2-bmi-f16c-rdrand-rdseed-fma",
        ),
    }
}

#[test]
fn of_a_report_drops_the_tolerances_of_figures_gone() {
    // Arrange
    let budget = budget_of(&[(
        "idle",
        profile_budget(
            &[("peaks.run", 10), ("scopes.old.peak", 4)],
            &[("scopes.old.peak", Tolerance::new(Some(1), None))],
        ),
    )]);
    let run = [measured("idle", &[("peaks.run", 12)])];

    // Act
    let recorded = Recording::of(&budget, &run, &target(), None);

    // Assert
    assert_eq!(
        recorded,
        budget_of(&[("idle", profile_budget(&[("peaks.run", 12)], &[]))])
    );
}

#[test]
fn of_a_report_keeps_the_tolerances_of_figures_still_measured() {
    // Arrange
    let tolerance = Tolerance::new(Some(4096), None);
    let budget = budget_of(&[(
        "idle",
        profile_budget(
            &[("storage.log.bytes_on_disk", 8192)],
            &[("storage.log.bytes_on_disk", tolerance)],
        ),
    )]);
    let run = [measured("idle", &[("storage.log.bytes_on_disk", 12288)])];

    // Act
    let recorded = Recording::of(&budget, &run, &target(), None);

    // Assert
    assert_eq!(
        recorded,
        budget_of(&[(
            "idle",
            profile_budget(
                &[("storage.log.bytes_on_disk", 12288)],
                &[("storage.log.bytes_on_disk", tolerance)]
            ),
        )])
    );
}

#[test]
fn of_a_report_leaves_other_targets_as_they_were() {
    // Arrange
    let mut budget = budget_of(&[("idle", profile_budget(&[("peaks.run", 10)], &[]))]);
    let other =
        budget_of(&[("idle", profile_budget(&[("peaks.run", 7)], &[]))]).targets[&target()].clone();
    let another_class = MeasuringTarget {
        cpu_class: String::from("amd64-cx16-lzcnt-rdtscp-sse3-ssse3-avx-avx2-bmi-f16c-rdrand-fma"),
        ..target()
    };
    budget.targets.insert(another_class.clone(), other.clone());
    let run = [measured("idle", &[("peaks.run", 12)])];

    // Act
    let recorded = Recording::of(&budget, &run, &target(), None);

    // Assert
    assert_eq!(recorded.targets[&another_class], other);
    assert_eq!(recorded.targets[&target()]["idle"].figures["peaks.run"], 12);
}

#[test]
fn of_a_report_records_the_conditions_it_was_measured_under() {
    // Arrange
    let budget = budget_of(&[("loop", profile_budget(&[("instructions", 5_000)], &[]))]);
    let run = MeasuredProfile {
        conditions: conditions("1.101.0"),
        ..measured("loop", &[("instructions", 5_100)])
    };

    // Act
    let recorded = Recording::of(&budget, &[run], &target(), None);

    // Assert
    assert_eq!(
        recorded.targets[&target()]["loop"].conditions,
        conditions("1.101.0")
    );
}

#[test]
fn of_a_report_writes_its_figures_as_the_target_s_budget() {
    // Arrange
    let budget = budget_of(&[
        ("idle", profile_budget(&[("peaks.run", 10)], &[])),
        ("retired", profile_budget(&[("peaks.run", 99)], &[])),
    ]);
    let run = [
        measured("idle", &[("peaks.run", 12), ("heap.allocations", 3)]),
        measured("busy", &[("peaks.run", 50)]),
    ];

    // Act
    let recorded = Recording::of(&budget, &run, &target(), None);

    // Assert
    assert_eq!(
        recorded,
        budget_of(&[
            ("busy", profile_budget(&[("peaks.run", 50)], &[])),
            (
                "idle",
                profile_budget(&[("heap.allocations", 3), ("peaks.run", 12)], &[])
            ),
        ])
    );
}

#[test]
fn of_one_profile_named_replaces_it_alone() {
    // Arrange
    let budget = budget_of(&[
        ("idle", profile_budget(&[("peaks.run", 10)], &[])),
        ("busy", profile_budget(&[("peaks.run", 50)], &[])),
    ]);
    let run = [measured("busy", &[("peaks.run", 40)])];

    // Act
    let recorded = Recording::of(&budget, &run, &target(), Some("busy"));

    // Assert
    assert_eq!(
        recorded,
        budget_of(&[
            ("busy", profile_budget(&[("peaks.run", 40)], &[])),
            ("idle", profile_budget(&[("peaks.run", 10)], &[])),
        ])
    );
}
