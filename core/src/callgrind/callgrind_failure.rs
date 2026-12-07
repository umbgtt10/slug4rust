// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use core::fmt;

// Why Callgrind's output could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallgrindFailure {
    MalformedCost { line: usize },
    NoInstructions,
}

impl fmt::Display for CallgrindFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MalformedCost { line } => write!(
                formatter,
                "Callgrind's output has a cost that is not a number at line {line}"
            ),
            Self::NoInstructions => write!(
                formatter,
                "Callgrind's output counts no instructions: its events name no `Ir`"
            ),
        }
    }
}
