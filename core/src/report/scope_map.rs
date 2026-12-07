// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;
use alloc::vec::Vec;

use crate::report::mapped_scope::MappedScope;

// What a run leaves for the subcommand: each scope in its slot's order, and
// the failure, if any, that makes its figures untrustworthy -- owned, so the
// subcommand reads back exactly what the run wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeMap {
    pub profile: String,
    pub seed: u64,
    pub failure: Option<String>,
    pub scopes: Vec<MappedScope>,
}
