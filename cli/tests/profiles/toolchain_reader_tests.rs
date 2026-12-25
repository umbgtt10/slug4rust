// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::fake_command_runner::FakeCommandRunner;
use crate::support::fake_file_store::FakeFileStore;
use crate::support::sample::RUSTC;
use crate::support::sample::TOOLCHAIN;
use crate::support::sample::TRIPLE;
use slug4rust_cli::profiles::toolchain::Toolchain;
use slug4rust_cli::profiles::toolchain_reader::ToolchainReader;
use slug4rust_cli::system::ports::unable::Unable;

#[test]
fn read_in_a_workspace_asks_its_rustc() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = FakeCommandRunner::new(&store).answering("rustc -vV", Some(0), RUSTC);

    // Act
    let _ = ToolchainReader::new(&runner).read("/w");

    // Assert
    assert_eq!(runner.calls()[0].directory.as_deref(), Some("/w"));
}

#[test]
fn read_of_rustc_s_version_is_its_host_and_its_first_line() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = FakeCommandRunner::new(&store).answering("rustc -vV", Some(0), RUSTC);

    // Act
    let toolchain = ToolchainReader::new(&runner).read("/w");

    // Assert
    assert_eq!(
        toolchain,
        Ok(Toolchain {
            triple: String::from(TRIPLE),
            version: String::from(TOOLCHAIN),
        })
    );
}

#[test]
fn read_when_rustc_fails_is_unable() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = FakeCommandRunner::new(&store).answering("rustc -vV", Some(1), "");

    // Act
    let toolchain = ToolchainReader::new(&runner).read("/w");

    // Assert
    assert_eq!(
        toolchain,
        Err(Unable::Failed {
            command: String::from("rustc -vV"),
            code: Some(1),
        })
    );
}

#[test]
fn read_when_rustc_names_no_host_is_unable() {
    // Arrange
    let store = FakeFileStore::new();
    let runner = FakeCommandRunner::new(&store).answering(
        "rustc -vV",
        Some(0),
        "rustc 1.99.1\nrelease: 1.99.1\n",
    );

    // Act
    let toolchain = ToolchainReader::new(&runner).read("/w");

    // Assert
    assert_eq!(toolchain, Err(Unable::NoHostTriple));
}
