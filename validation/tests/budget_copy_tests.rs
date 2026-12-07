// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use serde_json::Value;
use serde_json::from_str;
use std::fs::read_to_string;
use std::path::Path;
use validation::budget_copy::BudgetCopy;

fn classes(copy: &BudgetCopy) -> Vec<Value> {
    let budget: Value = from_str(&read_to_string(copy.path()).expect("the copy")).expect("JSON");
    budget["targets"]
        .as_object()
        .expect("targets")
        .values()
        .flat_map(|classes| classes.as_object().expect("classes").values().cloned())
        .collect()
}

#[test]
fn absent_names_a_file_not_there() {
    // Arrange & Act
    let copy = BudgetCopy::absent();

    // Assert
    assert!(!Path::new(&copy.path()).exists());
    assert!(copy.path().ends_with("slug4rust-budget.json"));
}

#[test]
fn corrupted_is_not_json() {
    // Arrange & Act
    let copy = BudgetCopy::recorded().corrupted();

    // Assert
    assert!(from_str::<Value>(&read_to_string(copy.path()).expect("the copy")).is_err());
}

#[test]
fn recorded_holds_every_profile_of_the_fixture_under_one_class() {
    // Arrange & Act
    let copy = BudgetCopy::recorded();

    // Assert
    let classes = classes(&copy);
    assert_eq!(classes.len(), 1);
    let mut names: Vec<&String> = classes[0].as_object().expect("profiles").keys().collect();
    names.sort();
    assert_eq!(names, ["aligned", "empty", "loop", "nested", "numbered"]);
    assert_eq!(
        classes[0]["loop"]["valgrind"]
            .as_str()
            .map(|version| version.starts_with("valgrind-")),
        Some(true)
    );
    assert_eq!(
        classes[0]["loop"]["toolchain"]
            .as_str()
            .map(|version| version.starts_with("rustc ")),
        Some(true)
    );
}

#[test]
fn with_figure_of_a_value_sets_it() {
    // Arrange
    let copy = BudgetCopy::recorded();

    // Act
    let copy = copy.with_figure("loop", "instructions", Some(7));

    // Assert
    assert_eq!(copy.figure("loop", "instructions"), Some(7));
}

#[test]
fn with_figure_of_none_removes_it() {
    // Arrange
    let copy = BudgetCopy::recorded();

    // Act
    let copy = copy.with_figure("loop", "scopes.work.instructions", None);

    // Assert
    assert_eq!(copy.figure("loop", "scopes.work.instructions"), None);
    assert!(copy.figure("loop", "instructions").is_some());
}

#[test]
fn with_profile_copied_budgets_it_under_the_new_name() {
    // Arrange
    let copy = BudgetCopy::recorded();

    // Act
    let copy = copy.with_profile_copied("empty", "gone");

    // Assert
    assert_eq!(
        copy.figure("gone", "instructions"),
        copy.figure("empty", "instructions")
    );
    assert!(copy.figure("gone", "instructions").is_some());
}

#[test]
fn with_toolchain_sets_every_profile_s() {
    // Arrange
    let copy = BudgetCopy::recorded();

    // Act
    let copy = copy.with_toolchain("rustc 1.0.0 (a28077b28 2015-05-13)");

    // Assert
    let classes = classes(&copy);
    for profile in classes[0].as_object().expect("profiles").values() {
        assert_eq!(profile["toolchain"], "rustc 1.0.0 (a28077b28 2015-05-13)");
    }
}

#[test]
fn without_profile_removes_it() {
    // Arrange
    let copy = BudgetCopy::recorded();

    // Act
    let copy = copy.without_profile("empty");

    // Assert
    assert_eq!(copy.figure("empty", "instructions"), None);
    assert!(copy.figure("loop", "instructions").is_some());
}
