// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::callgrind::callgrind_failure::CallgrindFailure;

#[test]
fn to_string_of_each_failure_says_what_could_not_be_read() {
    // Arrange
    let failures = [
        CallgrindFailure::MalformedCost { line: 12 },
        CallgrindFailure::NoInstructions,
    ];

    // Act
    let texts = failures.map(|failure| failure.to_string());

    // Assert
    assert_eq!(
        texts,
        [
            "Callgrind's output has a cost that is not a number at line 12",
            "Callgrind's output counts no instructions: its events name no `Ir`",
        ]
    );
}
