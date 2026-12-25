// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::fake_file_store::FakeFileStore;
use slug4rust_cli::system::ports::command_output::CommandOutput;
use slug4rust_cli::system::ports::command_runner::CommandRunner;
use slug4rust_cli::system::ports::invocation::Invocation;
use slug4rust_cli::system::ports::unable::Unable;
use std::cell::RefCell;

// Answers each command -- keyed by its program and first argument -- as it was
// told to, keeps every invocation, and on each call of a command writes into
// the fake store the next files queued for it, as the program would.
pub struct FakeCommandRunner<'a> {
    store: &'a FakeFileStore,
    answers: Vec<(String, CommandOutput)>,
    writes: RefCell<Vec<(String, Files)>>,
    calls: RefCell<Vec<Invocation>>,
}

impl<'a> FakeCommandRunner<'a> {
    pub const fn new(store: &'a FakeFileStore) -> Self {
        Self {
            store,
            answers: Vec::new(),
            writes: RefCell::new(Vec::new()),
            calls: RefCell::new(Vec::new()),
        }
    }

    pub fn answering(mut self, command: &str, code: Option<i32>, stdout: &str) -> Self {
        self.answers.push((
            String::from(command),
            CommandOutput {
                code,
                stdout: String::from(stdout),
                stderr: String::new(),
            },
        ));
        self
    }

    pub fn calls(&self) -> Vec<Invocation> {
        self.calls.borrow().clone()
    }

    pub fn writing(self, command: &str, files: &[(String, String)]) -> Self {
        self.writes
            .borrow_mut()
            .push((String::from(command), files.to_vec()));
        self
    }

    fn key(invocation: &Invocation) -> String {
        let first = invocation.arguments.first().map_or("", String::as_str);
        String::from(format!("{} {first}", invocation.program).trim_end())
    }
}

impl CommandRunner for FakeCommandRunner<'_> {
    fn run(&self, invocation: &Invocation) -> Result<CommandOutput, Unable> {
        self.calls.borrow_mut().push(invocation.clone());
        let key = Self::key(invocation);
        let queued = self
            .writes
            .borrow()
            .iter()
            .position(|(command, _)| *command == key);
        if let Some(index) = queued {
            let (_, files) = self.writes.borrow_mut().remove(index);
            for (path, text) in files {
                self.store.put(&path, &text);
            }
        }
        self.answers
            .iter()
            .find(|(command, _)| *command == key)
            .map(|(_, output)| output.clone())
            .ok_or_else(|| Unable::Launch {
                program: invocation.program.clone(),
                reason: String::from("the fake has no answer"),
            })
    }
}

type Files = Vec<(String, String)>;
