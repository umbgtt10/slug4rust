// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust_cli::system::ports::command_runner::CommandRunner;
use slug4rust_cli::system::ports::invocation::Invocation;
use slug4rust_cli::system::ports::unable::Unable;
use slug4rust_cli::system::system_command_runner::SystemCommandRunner;
use tempfile::TempDir;

fn cargo(arguments: &[&str], directory: Option<String>) -> Invocation {
    Invocation {
        program: String::from("cargo"),
        arguments: arguments
            .iter()
            .map(|argument| String::from(*argument))
            .collect(),
        directory,
        environment: Vec::new(),
        shows_errors: false,
        clears_environment: false,
    }
}

// Unix alone: on Windows, Git's `env` adds a TERM and a HOME of its own before
// it prints, and the environment is cleared only for runs under Valgrind,
// which is Linux's.
#[cfg(unix)]
#[test]
fn run_clearing_the_environment_hands_the_program_only_what_it_names() {
    // Arrange
    let invocation = Invocation {
        program: String::from("env"),
        arguments: Vec::new(),
        directory: None,
        environment: vec![(String::from("SLUG4RUST_PROFILE"), String::from("loop"))],
        shows_errors: false,
        clears_environment: true,
    };

    // Act
    let output = SystemCommandRunner.run(&invocation).expect("env starts");

    // Assert
    assert_eq!(output.code, Some(0));
    assert_eq!(output.stdout, "SLUG4RUST_PROFILE=loop\n");
}

#[test]
fn run_in_a_directory_runs_the_program_there() {
    // Arrange
    let empty = TempDir::new().expect("a scratch directory");
    let outside = cargo(
        &["metadata", "--format-version", "1", "--no-deps"],
        Some(empty.path().to_string_lossy().into_owned()),
    );

    // Act
    let output = SystemCommandRunner.run(&outside).expect("cargo starts");

    // Assert
    assert_ne!(output.code, Some(0));
    let here = SystemCommandRunner
        .run(&cargo(
            &["metadata", "--format-version", "1", "--no-deps"],
            None,
        ))
        .expect("cargo starts");
    assert_eq!(here.code, Some(0));
}

#[test]
fn run_of_a_program_captures_its_output_and_exit_code() {
    // Arrange
    let invocation = cargo(&["--version"], None);

    // Act
    let output = SystemCommandRunner.run(&invocation).expect("cargo starts");

    // Assert
    assert_eq!(output.code, Some(0));
    assert!(output.stdout.starts_with("cargo "), "{}", output.stdout);
}

#[test]
fn run_of_a_program_showing_its_errors_still_keeps_its_output() {
    // Arrange
    let invocation = Invocation {
        shows_errors: true,
        clears_environment: false,
        ..cargo(&["--version"], None)
    };

    // Act
    let output = SystemCommandRunner.run(&invocation).expect("cargo starts");

    // Assert
    assert_eq!(output.code, Some(0));
    assert!(output.stdout.starts_with("cargo "), "{}", output.stdout);
    assert_eq!(output.stderr, "");
}

#[test]
fn run_of_a_program_that_does_not_exist_is_unable_to_start_it() {
    // Arrange
    let invocation = Invocation {
        program: String::from("slug4rust-no-such-program"),
        arguments: Vec::new(),
        directory: None,
        environment: Vec::new(),
        shows_errors: false,
        clears_environment: false,
    };

    // Act
    let output = SystemCommandRunner.run(&invocation);

    // Assert
    assert!(
        matches!(&output, Err(Unable::Launch { program, .. }) if program == "slug4rust-no-such-program"),
        "{output:?}"
    );
}
