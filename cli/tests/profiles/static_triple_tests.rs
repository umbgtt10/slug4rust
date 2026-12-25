// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust_cli::profiles::static_triple::StaticTriple;
use slug4rust_cli::system::ports::unable::Unable;

#[test]
fn of_a_host_with_no_linux_musl_twin_is_unable_naming_it() {
    // Arrange & Act
    let triple = StaticTriple::of("x86_64-apple-darwin");

    // Assert
    assert_eq!(
        triple,
        Err(Unable::NoStaticTarget(String::from("x86_64-apple-darwin")))
    );
}

#[test]
fn of_a_linux_gnu_host_is_its_musl_twin() {
    // Arrange & Act
    let triples = [
        StaticTriple::of("x86_64-unknown-linux-gnu"),
        StaticTriple::of("aarch64-unknown-linux-gnu"),
    ];

    // Assert
    assert_eq!(
        triples,
        [
            Ok(String::from("x86_64-unknown-linux-musl")),
            Ok(String::from("aarch64-unknown-linux-musl")),
        ]
    );
}

#[test]
fn of_a_linux_musl_host_is_itself() {
    // Arrange & Act
    let triple = StaticTriple::of("x86_64-unknown-linux-musl");

    // Assert
    assert_eq!(triple, Ok(String::from("x86_64-unknown-linux-musl")));
}
