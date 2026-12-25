// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// A program to run: its arguments, the directory to run it in, the variables
// to add to its environment -- or, where the environment is cleared, the only
// variables it has -- and whether what it writes to standard error is shown as
// it goes rather than kept. Its standard output is always kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    pub program: String,
    pub arguments: Vec<String>,
    pub directory: Option<String>,
    pub environment: Vec<(String, String)>,
    pub shows_errors: bool,
    pub clears_environment: bool,
}
