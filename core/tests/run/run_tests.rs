// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::report::mapped_scope::MappedScope;
use slug4rust::run::run::Run;
use slug4rust::run::run_failure::RunFailure;
use slug4rust::run::scope_key::ScopeKey;

// A harness that must own what it measures through -- a cluster's
// instruments, kept past the profile's borrow -- holds a clone: its scopes are
// the run's, and so is a failure it causes.
#[test]
fn clone_opens_its_scopes_in_the_run_it_was_cloned_from() {
    // Arrange
    let run = Run::new("cluster", 2026);
    let instruments = run.clone();

    // Act
    run.scope("outer", || {
        instruments.scope_numbered("node", 3, || ());
        instruments.scope("outer", || ());
    });

    // Assert
    assert_eq!(
        run.mapped(),
        vec![
            MappedScope {
                name: String::from("outer"),
                number: None,
                parent: None,
            },
            MappedScope {
                name: String::from("node"),
                number: Some(3),
                parent: Some(0),
            },
        ]
    );
    assert_eq!(
        run.failure(),
        Some(RunFailure::ScopeReopened {
            scope: ScopeKey {
                name: "outer",
                number: None,
            }
        })
    );
}

#[test]
fn mapped_of_nested_scopes_keeps_each_with_the_slot_it_is_opened_inside() {
    // Arrange
    let run = Run::new("nested", 7);
    run.scope("outer", || run.scope_numbered("inner", 2, || ()));

    // Act
    let mapped = run.mapped();

    // Assert
    assert_eq!(
        mapped,
        [
            MappedScope {
                name: String::from("outer"),
                number: None,
                parent: None,
            },
            MappedScope {
                name: String::from("inner"),
                number: Some(2),
                parent: Some(0),
            },
        ]
    );
}

#[test]
fn profile_and_seed_are_the_run_s() {
    // Arrange & Act
    let run = Run::new("loop", 2026);

    // Assert
    assert_eq!((run.profile(), run.seed()), ("loop", 2026));
}

#[test]
fn scope_after_a_failure_keeps_the_first_failure() {
    // Arrange
    let run = Run::new("failing", 1);
    run.scope("a.b", || ());

    // Act
    run.scope("outer", || run.scope("outer", || ()));

    // Assert
    assert_eq!(
        run.failure(),
        Some(RunFailure::DotInName {
            scope: ScopeKey {
                name: "a.b",
                number: None
            }
        })
    );
}

#[test]
fn scope_gives_back_what_its_body_returns() {
    // Arrange
    let run = Run::new("loop", 2026);

    // Act
    let value = run.scope("outer", || 41 + 1);

    // Assert
    assert_eq!(value, 42);
    assert_eq!(run.failure(), None);
}

#[test]
fn scope_inside_another_runs_both_and_keeps_each() {
    // Arrange
    let run = Run::new("nested", 7);

    // Act
    let value = run.scope("outer", || run.scope_numbered("inner", 2, || "both ran"));

    // Assert
    assert_eq!(value, "both ran");
    assert_eq!(
        run.scopes(),
        [
            ScopeKey {
                name: "outer",
                number: None
            },
            ScopeKey {
                name: "inner",
                number: Some(2)
            }
        ]
    );
    assert_eq!(run.failure(), None);
}

#[test]
fn scope_naming_a_dot_runs_its_body_and_fails_the_run() {
    // Arrange
    let run = Run::new("dotted", 1);

    // Act
    let value = run.scope("a.b", || 3);

    // Assert
    assert_eq!(value, 3);
    assert_eq!(
        run.failure(),
        Some(RunFailure::DotInName {
            scope: ScopeKey {
                name: "a.b",
                number: None
            }
        })
    );
    assert_eq!(run.scopes(), Vec::new());
}

#[test]
fn scope_opened_again_after_closing_is_the_same_scope() {
    // Arrange
    let run = Run::new("numbered", 1);

    // Act
    let total = run.scope_numbered("node", 1, || 1) + run.scope_numbered("node", 1, || 2);

    // Assert
    assert_eq!(total, 3);
    assert_eq!(run.scopes().len(), 1);
    assert_eq!(run.failure(), None);
}

#[test]
fn scope_opened_inside_another_parent_runs_its_body_and_fails_the_run() {
    // Arrange
    let run = Run::new("moved", 1);
    run.scope("first", || run.scope("inner", || ()));

    // Act
    let value = run.scope("second", || run.scope("inner", || 9));

    // Assert
    assert_eq!(value, 9);
    assert_eq!(
        run.failure(),
        Some(RunFailure::ScopeMoved {
            scope: ScopeKey {
                name: "inner",
                number: None
            }
        })
    );
}

#[test]
fn scope_opened_inside_itself_runs_its_body_and_fails_the_run_once() {
    // Arrange
    let run = Run::new("reopened", 1);

    // Act
    let value = run.scope_numbered("node", 1, || {
        run.scope_numbered("node", 1, || run.scope_numbered("node", 1, || 5))
    });

    // Assert
    assert_eq!(value, 5);
    assert_eq!(
        run.failure(),
        Some(RunFailure::ScopeReopened {
            scope: ScopeKey {
                name: "node",
                number: Some(1)
            }
        })
    );
}
