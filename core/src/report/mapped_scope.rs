// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;

// A scope as its run's report holds it, by slot: its name and number, and the
// slot of the scope it is always opened inside, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MappedScope {
    pub name: String,
    pub number: Option<u32>,
    pub parent: Option<usize>,
}
