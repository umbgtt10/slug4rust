// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::fake_command_runner::FakeCommandRunner;
use crate::support::fake_file_store::FakeFileStore;
use slug4rust_cli::profiles::valgrind_version::ValgrindVersion;
use slug4rust_cli::system::ports::unable::Unable;

#[test]
fn read_of_an_installed_valgrind_is_its_version() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = FakeCommandRunner::new(&store).answering(
        "valgrind --version",
        Some(0),
        "valgrind-3.26.0\n",
    );

    // Act
    let version = ValgrindVersion::new(&runner).read();

    // Assert
    assert_eq!(version, Ok(String::from("valgrind-3.26.0")));
}

#[test]
fn read_when_valgrind_cannot_start_is_unable_naming_it() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = FakeCommandRunner::new(&store);

    // Act
    let version = ValgrindVersion::new(&runner).read();

    // Assert
    assert_eq!(
        version,
        Err(Unable::NoValgrind(String::from("the fake has no answer")))
    );
}

#[test]
fn read_when_valgrind_fails_is_unable_naming_its_exit_code() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = FakeCommandRunner::new(&store).answering("valgrind --version", Some(127), "");

    // Act
    let version = ValgrindVersion::new(&runner).read();

    // Assert
    assert_eq!(
        version,
        Err(Unable::NoValgrind(String::from(
            "valgrind --version exited with code 127"
        )))
    );
}
