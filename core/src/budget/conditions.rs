// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;

// What a figure was measured under, beyond the code: the compiler and the
// Valgrind that counted it. Either moving moves every figure, honestly.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Conditions {
    pub toolchain: String,
    pub valgrind: String,
}
