// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::profiles::profile::Profile;
use slug4rust::profiles::profile_runner::ProfileRunner;
use slug4rust::report::mapped_scope::MappedScope;
use slug4rust::report::scope_map::ScopeMap;
use slug4rust::run::run::Run;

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
            profile: String::from("nested"),
            seed: 2026,
            failure: None,
            scopes: vec![
                MappedScope {
                    name: String::from("outer"),
                    number: None,
                    parent: None,
                },
                MappedScope {
                    name: String::from("inner"),
                    number: Some(1),
                    parent: Some(0),
                },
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
        map.failure.as_deref(),
        Some("scope `outer` is opened inside itself, which Callgrind would count twice")
    );
}
