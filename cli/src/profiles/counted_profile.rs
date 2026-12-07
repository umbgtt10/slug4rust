// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::figures::figure::Figure;

// One profile counted under Callgrind: its figures, and the CPU class Valgrind
// presented it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountedProfile {
    pub name: String,
    pub cpu_class: String,
    pub figures: Vec<Figure>,
}
