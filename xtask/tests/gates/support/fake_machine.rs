// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use xtask::gates::machine::Machine;

// A machine of a test's choosing: its operating system, and the variables
// set in its environment.
pub struct FakeMachine {
    operating_system: String,
    variables: Vec<(String, String)>,
}

impl FakeMachine {
    pub fn new(operating_system: &str) -> Self {
        Self {
            operating_system: String::from(operating_system),
            variables: Vec::new(),
        }
    }

    pub fn with(mut self, name: &str, value: &str) -> Self {
        self.variables
            .push((String::from(name), String::from(value)));
        self
    }
}

impl Machine for FakeMachine {
    fn operating_system(&self) -> String {
        self.operating_system.clone()
    }

    fn variable(&self, name: &str) -> Option<String> {
        self.variables
            .iter()
            .find(|(held, _)| held == name)
            .map(|(_, value)| value.clone())
    }
}
