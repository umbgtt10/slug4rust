// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::env::split_paths;
use std::env::var_os;
use std::io::Error;
use std::path::PathBuf;
use std::process::Command;
use std::process::Stdio;

use crate::system::ports::command_output::CommandOutput;
use crate::system::ports::command_runner::CommandRunner;
use crate::system::ports::invocation::Invocation;
use crate::system::ports::unable::Unable;

// Runs a program on this machine and hands back what it wrote to standard
// output. One that shows its errors writes its standard error to the
// subcommand's as it goes, so a long build shows its progress and a report on
// standard output stays clean; one that does not hands that back too. One whose
// environment is cleared has only the variables it names.
pub struct SystemCommandRunner;

impl SystemCommandRunner {
    // The program to start: where the environment is cleared, found first on
    // this process's own PATH, since the program's has none.
    fn program(invocation: &Invocation) -> PathBuf {
        let named = PathBuf::from(&invocation.program);
        if !invocation.clears_environment || named.components().count() > 1 {
            return named;
        }
        var_os("PATH")
            .iter()
            .flat_map(split_paths)
            .map(|directory| directory.join(&named))
            .find(|candidate| candidate.is_file())
            .unwrap_or(named)
    }
}

impl CommandRunner for SystemCommandRunner {
    fn run(&self, invocation: &Invocation) -> Result<CommandOutput, Unable> {
        let mut command = Command::new(Self::program(invocation));
        if invocation.clears_environment {
            command.env_clear();
        }
        command.args(&invocation.arguments).envs(
            invocation
                .environment
                .iter()
                .map(|(name, value)| (name, value)),
        );
        if let Some(directory) = &invocation.directory {
            command.current_dir(directory);
        }
        let launch = |error: Error| Unable::Launch {
            program: invocation.program.clone(),
            reason: error.to_string(),
        };
        if invocation.shows_errors {
            command.stderr(Stdio::inherit());
        }
        let output = command.output().map_err(launch)?;
        Ok(CommandOutput {
            code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}
