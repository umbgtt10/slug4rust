// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::callgrind::join_failure::JoinFailure;

#[test]
fn to_string_of_each_failure_names_the_scope_and_why() {
    // Arrange
    let failures = [
        JoinFailure::CountsDisagree {
            scope: String::from("outer"),
        },
        JoinFailure::ProfileNotCounted,
        JoinFailure::ScopeNotCounted {
            scope: String::from("node 3"),
        },
        JoinFailure::ScopeRecursed {
            scope: String::from("outer"),
        },
    ];

    // Act
    let texts = failures.map(|failure| failure.to_string());

    // Assert
    assert_eq!(
        texts,
        [
            "scope `outer` counts fewer instructions than the scopes inside it",
            "Callgrind's output holds no profile trampoline: the profile did not run, or its symbols are not in Rust's v0 mangling -- add `-C symbol-mangling-version=v0` to the project's rustflags",
            "scope `node 3` has no trampoline in Callgrind's output",
            "scope `outer`'s trampoline is called inside itself in Callgrind's output: two trampolines were merged",
        ]
    );
}
