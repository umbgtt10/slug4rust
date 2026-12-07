// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// The compiler a profile target is built with, as `rustc -vV` names it: the
// host triple the budget is kept under, and the version line it records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toolchain {
    pub triple: String,
    pub version: String,
}
