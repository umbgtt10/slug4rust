// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::io::Error;
use std::process::Command;
use std::process::Stdio;

use crate::ports::command_output::CommandOutput;
use crate::ports::command_runner::CommandRunner;
use crate::ports::invocation::Invocation;
use crate::unable::Unable;

// Runs a program on this machine and hands back what it wrote to standard
// output. One that shows its errors writes its standard error to the
// subcommand's as it goes, so a long build shows its progress and a report on
// standard output stays clean; one that does not hands that back too.
pub struct SystemCommandRunner;

impl CommandRunner for SystemCommandRunner {
    fn run(&self, invocation: &Invocation) -> Result<CommandOutput, Unable> {
        let mut command = Command::new(&invocation.program);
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
