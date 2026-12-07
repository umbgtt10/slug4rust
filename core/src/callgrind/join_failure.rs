// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;
use core::fmt;

// Why a run's scope map and Callgrind's costs do not make figures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JoinFailure {
    CountsDisagree { scope: String },
    ProfileNotCounted,
    ScopeNotCounted { scope: String },
    ScopeRecursed { scope: String },
}

impl fmt::Display for JoinFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CountsDisagree { scope } => write!(
                formatter,
                "scope `{scope}` counts fewer instructions than the scopes inside it"
            ),
            Self::ProfileNotCounted => write!(
                formatter,
                "Callgrind's output holds no profile trampoline: the profile did not run, or its symbols are not in Rust's v0 mangling -- add `-C symbol-mangling-version=v0` to the project's rustflags"
            ),
            Self::ScopeNotCounted { scope } => write!(
                formatter,
                "scope `{scope}` has no trampoline in Callgrind's output"
            ),
            Self::ScopeRecursed { scope } => write!(
                formatter,
                "scope `{scope}`'s trampoline is called inside itself in Callgrind's output: two trampolines were merged"
            ),
        }
    }
}
