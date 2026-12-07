// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! The host's side of `cargo-slug4rust`: the `main` of a project's profile
//! target, and the ports it reads its environment and writes its report
//! through.

#![forbid(unsafe_code)]

pub mod environment;
pub mod file_report_sink;
pub mod process_environment;
pub mod profile_main;
pub mod report_sink;
pub mod sink_failure;
