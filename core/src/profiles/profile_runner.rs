// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;
use alloc::string::ToString;

use crate::profiles::profile::Profile;
use crate::report::scope_map::ScopeMap;
use crate::run::run::Run;
use crate::scopes::trampolines::Trampolines;

// A profile run in the profile trampoline, whose inclusive cost is the
// profile's total, and the scope map it leaves.
pub struct ProfileRunner;

impl ProfileRunner {
    #[must_use]
    pub fn run(profile: &Profile) -> ScopeMap {
        let run = Run::new(profile.name, profile.seed);
        Trampolines::profile(&|| (profile.body)(&run));
        ScopeMap {
            profile: String::from(profile.name),
            seed: profile.seed,
            failure: run.failure().map(|failure| failure.to_string()),
            scopes: run.mapped(),
        }
    }
}
