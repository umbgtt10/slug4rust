// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::run::run_failure::RunFailure;
use slug4rust::scopes::scope_key::ScopeKey;

const NODE: ScopeKey = ScopeKey {
    name: "node",
    number: Some(1),
};

#[test]
fn to_string_of_each_failure_names_the_scope_and_why() {
    // Arrange
    let failures = [
        RunFailure::DotInName { scope: NODE },
        RunFailure::ScopeMoved { scope: NODE },
        RunFailure::ScopeReopened { scope: NODE },
        RunFailure::TooManyScopes { scope: NODE },
    ];

    // Act
    let texts = failures.map(|failure| failure.to_string());

    // Assert
    assert_eq!(
        texts,
        [
            "scope `node 1` names a `.`, which a figure's path cannot hold",
            "scope `node 1` is opened inside another scope than it first was, so its own count cannot be taken from its parent's",
            "scope `node 1` is opened inside itself, which Callgrind would count twice",
            "scope `node 1` is one past the 256 a run can hold",
        ]
    );
}
