// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::env::consts::EXE_SUFFIX;
use std::env::var_os;
use std::ffi::OsString;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;
use std::sync::PoisonError;

use serde_json::Value;
use serde_json::from_slice;
use serde_json::from_str;

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

// One run of the built `cargo-slug4rust`, as cargo runs it -- `slug4rust`
// first -- in a fixture workspace, keeping what it printed and its exit code.
// Runs go one at a time: a package's scope maps and Callgrind's files are
// fixed paths under the fixture's target directory, and two runs at once
// would each remove the other's. The binary is the one a workspace test run
// builds, in the `debug` folder of the target directory `cargo metadata`
// names. Without Valgrind, the run's PATH is the directory of the cargo
// running the tests alone, which holds cargo and rustc and nothing else.
pub struct SubcommandRun {
    stdout: String,
    stderr: String,
    exit_code: Option<i32>,
}

impl SubcommandRun {
    #[must_use]
    pub fn in_broken(arguments: &[&str]) -> Self {
        Self::run(&Self::fixture().join("broken"), arguments, Vec::new())
    }

    // A run in the configured fixture from a shell that exports no RUSTFLAGS,
    // so the project's own configuration is all the build has to go by.
    #[must_use]
    pub fn in_configured(arguments: &[&str]) -> Self {
        let mut command = Self::command(&Self::fixture().join("configured"), arguments);
        command.env_remove("RUSTFLAGS");
        Self::started(command)
    }

    #[must_use]
    pub fn in_fixture(arguments: &[&str]) -> Self {
        Self::run(&Self::fixture(), arguments, Vec::new())
    }

    fn started(command: Command) -> Self {
        let _one = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
        let mut command = command;
        let output = command.output().expect("the built subcommand starts");
        Self {
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
            exit_code: output.status.code(),
        }
    }

    #[must_use]
    pub fn without_valgrind(arguments: &[&str]) -> Self {
        let cargo = PathBuf::from(Self::cargo());
        let tools = cargo
            .parent()
            .map_or_else(OsString::new, |directory| directory.as_os_str().to_owned());
        Self::run(
            &Self::fixture(),
            arguments,
            vec![(OsString::from("PATH"), tools)],
        )
    }

    // A run whose environment carries one more variable, `padding` bytes
    // long, as another shell's or another machine's would.
    #[must_use]
    pub fn in_fixture_padded(arguments: &[&str], padding: usize) -> Self {
        let variable = (
            OsString::from("SLUG4RUST_PADDING"),
            OsString::from("x".repeat(padding)),
        );
        Self::run(&Self::fixture(), arguments, vec![variable])
    }

    fn run(directory: &Path, arguments: &[&str], variables: Vec<(OsString, OsString)>) -> Self {
        let mut command = Self::command(directory, arguments);
        command.envs(variables);
        Self::started(command)
    }

    #[must_use]
    pub const fn exit_code(&self) -> Option<i32> {
        self.exit_code
    }

    // A figure of one profile in a report printed as JSON; none if the report
    // lacks either.
    #[must_use]
    pub fn figure(&self, profile: &str, path: &str) -> Option<u64> {
        let document: Value = from_str(&self.stdout).ok()?;
        document["profiles"]
            .as_array()?
            .iter()
            .find(|run| run["name"] == profile)?["figures"]
            .get(path)?
            .as_u64()
    }

    #[must_use]
    pub fn stderr(&self) -> &str {
        &self.stderr
    }

    #[must_use]
    pub fn stdout(&self) -> &str {
        &self.stdout
    }

    fn binary() -> PathBuf {
        let output = Command::new(Self::cargo())
            .args(["metadata", "--format-version", "1", "--no-deps"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .expect("cargo starts");
        let metadata: Value = from_slice(&output.stdout).expect("cargo metadata writes JSON");
        Path::new(
            metadata["target_directory"]
                .as_str()
                .expect("cargo metadata names the target directory"),
        )
        .join("debug")
        .join(format!("cargo-slug4rust{EXE_SUFFIX}"))
    }

    fn cargo() -> OsString {
        var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"))
    }

    fn command(directory: &Path, arguments: &[&str]) -> Command {
        let mut command = Command::new(Self::binary());
        command
            .arg("slug4rust")
            .args(arguments)
            .current_dir(directory);
        command
    }

    fn fixture() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("fixture")
    }
}
