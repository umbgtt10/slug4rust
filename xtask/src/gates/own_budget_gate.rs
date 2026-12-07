// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use serge4rust::gates::gate::Gate;
use serge4rust::gates::gate_failure::GateFailure;
use serge4rust::process::directory_runner::DirectoryRunner;

use crate::gates::machine::Machine;

const BUDGET: &str = "slug4rust-budget.json";
const LINUX: &str = "linux";
const OVER: i32 = 1;

// The tool gates itself: this checkout's subcommand, built from source in
// release, checks the fixture against the fixture's own budget, run in the
// fixture's workspace as a user would run it. A figure that moved fails
// naming the budget; any other end is serge4rust's CouldNotRun.
//
// Off Linux, where Valgrind does not run, it is left out, and its label says
// why. A CI runner is held to the budget like any machine: GitHub's
// ubuntu-latest presented the CPU class the budget was recorded under, ran the
// same Valgrind, and counted every figure as the owner's laptop had.
pub struct OwnBudgetGate<'a> {
    runner: &'a dyn DirectoryRunner,
    machine: &'a dyn Machine,
    manifest_path: String,
    fixture: String,
}

impl<'a> OwnBudgetGate<'a> {
    #[must_use]
    pub const fn new(
        runner: &'a dyn DirectoryRunner,
        machine: &'a dyn Machine,
        manifest_path: String,
        fixture: String,
    ) -> Self {
        Self {
            runner,
            machine,
            manifest_path,
            fixture,
        }
    }

    // Why the gate is not run here, if it is not.
    fn left_out(&self) -> Option<String> {
        let operating_system = self.machine.operating_system();
        (operating_system != LINUX).then(|| format!("Valgrind does not run on {operating_system}"))
    }
}

impl Gate for OwnBudgetGate<'_> {
    fn label(&self) -> String {
        self.left_out().map_or_else(
            || String::from("Own budget"),
            |reason| format!("Own budget, left out: {reason}"),
        )
    }

    fn run(&self) -> Result<(), GateFailure> {
        if self.left_out().is_some() {
            return Ok(());
        }
        let args = [
            "run",
            "--quiet",
            "--release",
            "--manifest-path",
            &self.manifest_path,
            "--bin",
            "cargo-slug4rust",
            "--",
            "slug4rust",
            "check",
        ]
        .map(String::from);

        // 1 is a figure over its budget, unbudgeted, missing or measured under
        // another toolchain; 2, a run that could not be measured, is never a
        // verdict, so never read as one, nor is a build that failed or a signal.
        match self
            .runner
            .run_streaming_in(&self.fixture, "cargo", &args)?
        {
            Some(0) => Ok(()),
            Some(OVER) => Err(GateFailure::Own {
                reason: format!("the fixture's figures moved from {}/{BUDGET}", self.fixture),
            }),
            exit_code => Err(GateFailure::CouldNotRun { exit_code }),
        }
    }
}
