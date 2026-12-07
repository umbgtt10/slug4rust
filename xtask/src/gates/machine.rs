// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// The machine a gate runs on, as the own budget asks it: its operating
// system, and a variable of its environment.
pub trait Machine {
    fn operating_system(&self) -> String;
    fn variable(&self, name: &str) -> Option<String>;
}
