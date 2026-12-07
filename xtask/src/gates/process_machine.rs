// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::env::consts::OS;
use std::env::var;

use crate::gates::machine::Machine;

// This process's machine: the operating system it was built for, and its
// environment.
pub struct ProcessMachine;

impl Machine for ProcessMachine {
    fn operating_system(&self) -> String {
        String::from(OS)
    }

    fn variable(&self, name: &str) -> Option<String> {
        var(name).ok()
    }
}
