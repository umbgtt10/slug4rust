// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use xtask::gates::machine::Machine;

// A machine of a test's choosing: its operating system.
pub struct FakeMachine {
    operating_system: String,
}

impl FakeMachine {
    pub fn new(operating_system: &str) -> Self {
        Self {
            operating_system: String::from(operating_system),
        }
    }
}

impl Machine for FakeMachine {
    fn operating_system(&self) -> String {
        self.operating_system.clone()
    }
}
