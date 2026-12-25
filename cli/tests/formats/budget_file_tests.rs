// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::budget::conditions::Conditions;
use slug4rust::budget::measuring_target::MeasuringTarget;
use slug4rust_cli::formats::budget_file::BudgetFile;
use slug4rust_cli::system::ports::unable::Unable;

const BUDGET: &str = "slug4rust-budget.json";
const UNSORTED: &str = r#"{
  "slug4rust": "budget",
  "version": 1,
  "targets": {
    "x86_64-unknown-linux-gnu": {
      "amd64-cx16-sse3": {
        "nested": {
          "toolchain": "rustc 1.100.1 (e5efc3ed1 2026-11-20)",
          "valgrind": "valgrind-3.26.0",
          "figures": {
            "scopes.outer.instructions": 7807,
            "instructions": 8729
          },
          "tolerances": {
            "instructions": {
              "absolute": 10,
              "relative": 0.001
            }
          }
        },
        "empty": {
          "toolchain": "rustc 1.100.1 (e5efc3ed1 2026-11-20)",
          "valgrind": "valgrind-3.26.0",
          "figures": {
            "instructions": 140
          }
        }
      }
    }
  }
}
"#;

fn target() -> MeasuringTarget {
    MeasuringTarget {
        triple: String::from("x86_64-unknown-linux-gnu"),
        cpu_class: String::from("amd64-cx16-sse3"),
    }
}

#[test]
fn read_of_a_budget_keeps_each_profile_s_conditions() {
    // Arrange & Act
    let budget = BudgetFile::read(BUDGET, UNSORTED).expect("a budget");

    // Assert
    assert_eq!(
        budget.targets[&target()]["nested"].conditions,
        Conditions {
            toolchain: String::from("rustc 1.100.1 (e5efc3ed1 2026-11-20)"),
            valgrind: String::from("valgrind-3.26.0"),
        }
    );
}

#[test]
fn read_of_a_budget_of_an_unknown_version_fails() {
    // Arrange
    let text = UNSORTED.replace("\"version\": 1", "\"version\": 7");

    // Act
    let budget = BudgetFile::read(BUDGET, &text);

    // Assert
    assert_eq!(
        budget,
        Err(Unable::UnreadableBudget {
            path: String::from(BUDGET),
            reason: String::from("it is version 7; this slug4rust reads version 1"),
        })
    );
}

#[test]
fn read_of_text_that_is_not_a_budget_fails() {
    // Arrange
    let text = "{\"slug4rust\": \"report\", \"version\": 1, \"targets\": {}}";

    // Act
    let budget = BudgetFile::read(BUDGET, text);

    // Assert
    assert_eq!(
        budget,
        Err(Unable::UnreadableBudget {
            path: String::from(BUDGET),
            reason: String::from("it is a report, not a budget"),
        })
    );
    assert!(matches!(
        BudgetFile::read(BUDGET, "[]"),
        Err(Unable::UnreadableBudget { .. })
    ));
}

#[test]
fn read_of_what_write_wrote_is_the_same_budget() {
    // Arrange
    let budget = BudgetFile::read(BUDGET, UNSORTED).expect("a budget");

    // Act
    let again = BudgetFile::read(BUDGET, &BudgetFile::write(&budget));

    // Assert
    assert_eq!(budget.targets[&target()].len(), 2);
    assert_eq!(again, Ok(budget));
}

#[test]
fn write_of_a_budget_sorts_its_keys() {
    // Arrange
    let budget = BudgetFile::read(BUDGET, UNSORTED).expect("a budget");

    // Act
    let text = BudgetFile::write(&budget);

    // Assert
    assert_eq!(
        text,
        r#"{
  "slug4rust": "budget",
  "version": 1,
  "targets": {
    "x86_64-unknown-linux-gnu": {
      "amd64-cx16-sse3": {
        "empty": {
          "toolchain": "rustc 1.100.1 (e5efc3ed1 2026-11-20)",
          "valgrind": "valgrind-3.26.0",
          "figures": {
            "instructions": 140
          }
        },
        "nested": {
          "toolchain": "rustc 1.100.1 (e5efc3ed1 2026-11-20)",
          "valgrind": "valgrind-3.26.0",
          "figures": {
            "instructions": 8729,
            "scopes.outer.instructions": 7807
          },
          "tolerances": {
            "instructions": {
              "absolute": 10,
              "relative": 0.001
            }
          }
        }
      }
    }
  }
}
"#
    );
}
