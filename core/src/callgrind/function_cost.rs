// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// A function's instructions in Callgrind's output: its own, and those of the
// calls it makes, each counted inclusive of what the callee calls.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FunctionCost {
    pub own: u64,
    pub calls: u64,
}
