// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::system::ports::command_runner::CommandRunner;
use crate::system::ports::invocation::Invocation;
use crate::system::ports::unable::Unable;

// Valgrind's version, `valgrind --version`: asked first, since nothing can be
// counted without it, and recorded with the figures it counted.
pub struct ValgrindVersion<'a> {
    runner: &'a dyn CommandRunner,
}

impl<'a> ValgrindVersion<'a> {
    #[must_use]
    pub fn new(runner: &'a dyn CommandRunner) -> Self {
        Self { runner }
    }

    pub fn read(&self) -> Result<String, Unable> {
        let output = self
            .runner
            .run(&Invocation {
                program: String::from("valgrind"),
                arguments: vec![String::from("--version")],
                directory: None,
                environment: Vec::new(),
                shows_errors: false,
                clears_environment: false,
            })
            .map_err(|unable| match unable {
                Unable::Launch { reason, .. } => Unable::NoValgrind(reason),
                other => other,
            })?;
        match output.code {
            Some(0) => Ok(String::from(output.stdout.trim())),
            Some(code) => Err(Unable::NoValgrind(format!(
                "valgrind --version exited with code {code}"
            ))),
            None => Err(Unable::NoValgrind(String::from(
                "valgrind --version was ended by a signal",
            ))),
        }
    }
}
