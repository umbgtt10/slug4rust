// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use serde_json::Value;
use serde_json::from_str;

use crate::profiles::profile_target::ProfileTarget;
use crate::profiles::work_paths::WorkPaths;
use crate::system::ports::command_runner::CommandRunner;
use crate::system::ports::invocation::Invocation;
use crate::system::ports::unable::Unable;

const TARGET: &str = "slug";

// Builds a project's profile target as the design has it -- for the static
// triple it is handed, released, not stripped, with the project's own flags: the profile is the binary the
// project builds, and a project's `--cfg`s, its portable backends' among them,
// stay in force -- into a target directory of its own, and finds the `slug`
// executable in cargo's messages: cargo, not a guess, says where it is. Its
// symbols are in Rust's v0 mangling, which carries each trampoline's slot, by
// the toolchain's default; a project on another sets it in its own flags.
pub struct ProfileBuilder<'a> {
    runner: &'a dyn CommandRunner,
}

impl<'a> ProfileBuilder<'a> {
    #[must_use]
    pub fn new(runner: &'a dyn CommandRunner) -> Self {
        Self { runner }
    }

    pub fn build(
        &self,
        target: &ProfileTarget,
        paths: &WorkPaths,
        triple: &str,
    ) -> Result<String, Unable> {
        let output = self.runner.run(&Invocation {
            program: String::from("cargo"),
            arguments: [
                "build",
                "--release",
                "--package",
                &target.package,
                "--test",
                TARGET,
                "--target",
                triple,
                "--target-dir",
                &paths.build(),
                "--message-format=json-render-diagnostics",
            ]
            .map(String::from)
            .to_vec(),
            directory: Some(target.workspace_root.clone()),
            environment: vec![(
                String::from("CARGO_PROFILE_RELEASE_STRIP"),
                String::from("none"),
            )],
            shows_errors: true,
            clears_environment: false,
        })?;
        if output.code != Some(0) {
            return Err(Unable::Failed {
                command: format!(
                    "cargo build --release --package {} --test {TARGET} --target {triple}",
                    target.package
                ),
                code: output.code,
            });
        }
        output
            .stdout
            .lines()
            .filter_map(|line| from_str::<Value>(line).ok())
            .find_map(|message| Self::executable(&message))
            .ok_or_else(|| Unable::NoProfileExecutable(target.package.clone()))
    }

    // The executable a message names, if it is the `slug` test's artifact.
    fn executable(message: &Value) -> Option<String> {
        let built = message["reason"] == "compiler-artifact"
            && message["target"]["name"] == TARGET
            && message["target"]["kind"]
                .as_array()
                .is_some_and(|kinds| kinds.iter().any(|kind| kind == "test"));
        built
            .then(|| message["executable"].as_str().map(String::from))
            .flatten()
    }
}
