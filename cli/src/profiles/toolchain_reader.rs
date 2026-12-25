// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::profiles::toolchain::Toolchain;
use crate::system::ports::command_runner::CommandRunner;
use crate::system::ports::invocation::Invocation;
use crate::system::ports::unable::Unable;

const HOST: &str = "host: ";

// The toolchain a workspace builds with: `rustc -vV` run in it, so a
// toolchain file there is honoured -- its `host:` line, and its first line,
// which names the version and the commit.
pub struct ToolchainReader<'a> {
    runner: &'a dyn CommandRunner,
}

impl<'a> ToolchainReader<'a> {
    #[must_use]
    pub fn new(runner: &'a dyn CommandRunner) -> Self {
        Self { runner }
    }

    pub fn read(&self, directory: &str) -> Result<Toolchain, Unable> {
        let output = self.runner.run(&Invocation {
            program: String::from("rustc"),
            arguments: vec![String::from("-vV")],
            directory: Some(String::from(directory)),
            environment: Vec::new(),
            shows_errors: false,
            clears_environment: false,
        })?;
        if output.code != Some(0) {
            return Err(Unable::Failed {
                command: String::from("rustc -vV"),
                code: output.code,
            });
        }
        let triple = output
            .stdout
            .lines()
            .find_map(|line| line.strip_prefix(HOST))
            .map(|triple| String::from(triple.trim()))
            .ok_or(Unable::NoHostTriple)?;
        let version = output.stdout.lines().next().unwrap_or_default();
        Ok(Toolchain {
            triple,
            version: String::from(version.trim()),
        })
    }
}
