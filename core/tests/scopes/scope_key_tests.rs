// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::scopes::scope_key::ScopeKey;

#[test]
fn to_string_of_a_key_without_a_number_is_its_name() {
    // Arrange
    let key = ScopeKey {
        name: "store",
        number: None,
    };

    // Act
    let text = key.to_string();

    // Assert
    assert_eq!(text, "store");
}

#[test]
fn to_string_of_a_numbered_key_is_its_name_and_number() {
    // Arrange
    let key = ScopeKey {
        name: "node",
        number: Some(3),
    };

    // Act
    let text = key.to_string();

    // Assert
    assert_eq!(text, "node 3");
}
