// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::run::run_failure::RunFailure;
use crate::scopes::scope_key::ScopeKey;
use crate::scopes::trampolines::Trampolines;

// The slot of each scope a run opens, given on its first opening and kept: a
// scope's every call runs in the one trampoline.
pub struct ScopeTable {
    keys: Vec<ScopeKey>,
}

impl ScopeTable {
    #[must_use]
    pub const fn new() -> Self {
        Self { keys: Vec::new() }
    }

    #[must_use]
    pub fn keys(&self) -> &[ScopeKey] {
        &self.keys
    }

    pub fn slot(&mut self, key: ScopeKey) -> Result<usize, RunFailure> {
        if let Some(slot) = self.keys.iter().position(|kept| *kept == key) {
            return Ok(slot);
        }
        if self.keys.len() == Trampolines::SLOTS {
            return Err(RunFailure::TooManyScopes { scope: key });
        }
        self.keys.push(key);
        Ok(self.keys.len() - 1)
    }
}

impl Default for ScopeTable {
    fn default() -> Self {
        Self::new()
    }
}
