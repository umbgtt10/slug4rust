// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use core::fmt;

use crate::scopes::scope_key::ScopeKey;
use crate::scopes::trampolines::Trampolines;

// What makes a run's figures untrustworthy: the run goes on, so the profile
// completes, and the failure is reported in its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunFailure {
    DotInName { scope: ScopeKey },
    ScopeMoved { scope: ScopeKey },
    ScopeReopened { scope: ScopeKey },
    TooManyScopes { scope: ScopeKey },
}

impl fmt::Display for RunFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DotInName { scope } => write!(
                formatter,
                "scope `{scope}` names a `.`, which a figure's path cannot hold"
            ),
            Self::ScopeMoved { scope } => write!(
                formatter,
                "scope `{scope}` is opened inside another scope than it first was, so its own count cannot be taken from its parent's"
            ),
            Self::ScopeReopened { scope } => write!(
                formatter,
                "scope `{scope}` is opened inside itself, which Callgrind would count twice"
            ),
            Self::TooManyScopes { scope } => write!(
                formatter,
                "scope `{scope}` is one past the {} a run can hold",
                Trampolines::SLOTS
            ),
        }
    }
}
