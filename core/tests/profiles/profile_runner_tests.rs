// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::profiles::profile::Profile;
use slug4rust::profiles::profile_runner::ProfileRunner;
use slug4rust::report::scope_map::ScopeMap;
use slug4rust::run::run::Run;
use slug4rust::run::run_failure::RunFailure;
use slug4rust::scopes::scope_key::ScopeKey;

fn nested(run: &Run) {
    run.scope("outer", || run.scope_numbered("inner", 1, || ()));
}

fn reopened(run: &Run) {
    run.scope("outer", || run.scope("outer", || ()));
}

#[test]
fn run_of_a_profile_maps_its_scopes_in_slot_order() {
    // Arrange
    let profile = Profile {
        name: "nested",
        seed: 2026,
        body: nested,
    };

    // Act
    let map = ProfileRunner::run(&profile);

    // Assert
    assert_eq!(
        map,
        ScopeMap {
            profile: "nested",
            seed: 2026,
            failure: None,
            scopes: vec![
                ScopeKey {
                    name: "outer",
                    number: None
                },
                ScopeKey {
                    name: "inner",
                    number: Some(1)
                }
            ],
        }
    );
}

#[test]
fn run_of_a_profile_that_fails_carries_the_failure() {
    // Arrange
    let profile = Profile {
        name: "reopened",
        seed: 1,
        body: reopened,
    };

    // Act
    let map = ProfileRunner::run(&profile);

    // Assert
    assert_eq!(
        map.failure,
        Some(RunFailure::ScopeReopened {
            scope: ScopeKey {
                name: "outer",
                number: None
            }
        })
    );
}
