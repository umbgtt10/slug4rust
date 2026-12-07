// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;

// Where a budget's figures hold: the target triple, and the CPU class Valgrind
// presented the program -- a program that dispatches on the CPU's features runs
// other instructions under another class.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct MeasuringTarget {
    pub triple: String,
    pub cpu_class: String,
}
