// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// Valgrind runs on Linux alone: elsewhere there is nothing these scenarios
// could count, and they are left out of the build rather than passed.
#[cfg(target_os = "linux")]
mod budget_copy_tests;
#[cfg(target_os = "linux")]
mod subcommand_run_tests;
