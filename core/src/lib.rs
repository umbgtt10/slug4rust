// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! The counting behind `cargo-slug4rust`: scopes whose instructions Callgrind
//! counts as a never-inlined trampoline's, runs and profiles, and the scope map
//! a run writes for the subcommand.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod callgrind;
pub mod profiles;
pub mod report;
pub mod run;
pub mod scopes;
