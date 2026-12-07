// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::budget::check_outcome::CheckOutcome;
use slug4rust::budget::figure_verdict::FigureVerdict;
use slug4rust::budget::measuring_target::MeasuringTarget;
use slug4rust::budget::profile_check::ProfileCheck;
use slug4rust::budget::verdict::Verdict;
use slug4rust_cli::formats::check_json::CheckJson;

fn outcome() -> CheckOutcome {
    CheckOutcome {
        target: MeasuringTarget {
            triple: String::from("x86_64-unknown-linux-gnu"),
            cpu_class: String::from("amd64-cx16-sse3"),
        },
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
fn write_of_a_check_whose_toolchain_moved_is_that_verdict() {
    // Arrange
    let mut outcome = outcome();
    outcome.profiles[0].figures = vec![
        verdict("instructions", Some(3), Some(4), Verdict::ToolchainMoved),
        verdict(
            "scopes.node 1.instructions",
            Some(10),
            Some(12),
            Verdict::Over,
        ),
    ];

    // Act
    let text = CheckJson::write(&outcome);

    // Assert
    assert!(
        text.contains(r#""verdict":"toolchain moved","profiles""#),
        "{text}"
    );
}

#[test]
fn write_of_a_check_with_nothing_failing_is_within() {
    // Arrange
    let mut outcome = outcome();
    outcome.profiles[0].figures.truncate(2);

    // Act
    let text = CheckJson::write(&outcome);

    // Assert
    assert!(text.contains(r#""verdict":"within","profiles""#), "{text}");
}

#[test]
fn write_of_a_check_with_one_figure_in_each_verdict_is_the_documented_json() {
    // Arrange
    let outcome = outcome();

    // Act
    let text = CheckJson::write(&outcome);

    // Assert
    assert_eq!(
        text,
        concat!(
            r#"{"slug4rust":"check","version":1,"target":{"triple":"x86_64-unknown-linux-gnu","cpu_class":"amd64-cx16-sse3"},"verdict":"over","profiles":[{"name":"idle","figures":["#,
            r#"{"path":"instructions","budget":3,"measured":3,"allowed":3,"verdict":"within"},"#,
            r#"{"path":"scopes.a.instructions","budget":100,"measured":99,"allowed":100,"verdict":"gain"},"#,
            r#"{"path":"scopes.node 1.instructions","budget":10,"measured":12,"allowed":10,"verdict":"over"},"#,
            r#"{"path":"scopes.new.instructions","budget":null,"measured":5,"allowed":null,"verdict":"unbudgeted"},"#,
            r#"{"path":"scopes.gone.instructions","budget":4,"measured":null,"allowed":4,"verdict":"missing"}"#,
            "]}]}\n"
        )
    );
}
