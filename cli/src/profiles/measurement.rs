// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::budget::conditions::Conditions;
use slug4rust::budget::measured_profile::MeasuredProfile;
use slug4rust::budget::measuring_target::MeasuringTarget;

// Every profile of a target counted: the triple and CPU class they were
// counted on, the toolchain and Valgrind that counted them, and their figures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Measurement {
    pub target: MeasuringTarget,
    pub conditions: Conditions,
    pub profiles: Vec<MeasuredProfile>,
}
