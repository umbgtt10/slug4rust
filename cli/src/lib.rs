// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! `cargo slug4rust`: finds a project's profile target, builds it, counts each
//! profile's instructions under Callgrind, and reports the figures, checks them
//! against the budget or records them as it.

pub mod command_line;
pub mod entry_point;
pub mod formats;
pub mod outcome;
pub mod ports;
pub mod profiles;
pub mod system;
pub mod unable;
