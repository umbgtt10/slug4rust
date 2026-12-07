// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::run::run::Run;

// A load profile: a plain function, with the name its figures go by and the
// seed its scenario draws from.
#[derive(Debug, Clone, Copy)]
pub struct Profile {
    pub name: &'static str,
    pub seed: u64,
    pub body: fn(&Run),
}
