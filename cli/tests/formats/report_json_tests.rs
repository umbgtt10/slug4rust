// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::budget::conditions::Conditions;
use slug4rust::budget::measured_profile::MeasuredProfile;
use slug4rust::budget::measuring_target::MeasuringTarget;
use slug4rust::figures::figure::Figure;
use slug4rust_cli::formats::report_json::ReportJson;
use slug4rust_cli::profiles::measurement::Measurement;

fn conditions() -> Conditions {
    Conditions {
        toolchain: String::from("rustc 1.100.1 (e5efc3ed1 2026-11-20)"),
        valgrind: String::from("valgrind-3.26.0"),
    }
}

#[test]
fn write_of_a_measurement_is_the_documented_json() {
    // Arrange
    let measurement = Measurement {
        target: MeasuringTarget {
            triple: String::from("x86_64-unknown-linux-gnu"),
            cpu_class: String::from("amd64-cx16-sse3"),
        },
        conditions: conditions(),
        profiles: vec![MeasuredProfile {
            name: String::from("loop"),
            figures: vec![
                Figure {
                    path: String::from("instructions"),
                    value: 5_000,
                },
                Figure {
                    path: String::from("scopes.work.instructions"),
                    value: 4_000,
                },
            ],
            conditions: conditions(),
        }],
    };

    // Act
    let text = ReportJson::write(&measurement);

    // Assert
    assert_eq!(
        text,
        concat!(
            r#"{"slug4rust":"report","version":1,"#,
            r#""target":{"triple":"x86_64-unknown-linux-gnu","cpu_class":"amd64-cx16-sse3"},"#,
            r#""toolchain":"rustc 1.100.1 (e5efc3ed1 2026-11-20)","valgrind":"valgrind-3.26.0","#,
            r#""profiles":[{"name":"loop","figures":{"instructions":5000,"scopes.work.instructions":4000}}]}"#,
            "\n"
        )
    );
}
