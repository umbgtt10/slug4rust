// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::run::run_failure::RunFailure;
use crate::scopes::scope_key::ScopeKey;

// What a run leaves for the subcommand: each scope in its slot's order, and
// the failure, if any, that makes its figures untrustworthy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeMap {
    pub profile: &'static str,
    pub seed: u64,
    pub failure: Option<RunFailure>,
    pub scopes: Vec<ScopeKey>,
}
