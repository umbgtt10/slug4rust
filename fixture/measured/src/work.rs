// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::hint::black_box;

// A loop of known length, kept from being folded away: its count of
// instructions grows by the same amount with each round.
pub struct Work;

impl Work {
    // A loop as long as a buffer on the stack sits past a 64-byte boundary:
    // work that depends on where the stack starts, as a copy's alignment
    // prologue or a vector loop's does.
    #[inline(never)]
    #[must_use]
    pub fn aligned() -> u64 {
        let buffer = black_box([0_u8; 64]);
        let offset = black_box(&buffer).as_ptr().addr() % 64;
        Self::summed(offset as u64)
    }

    #[inline(never)]
    #[must_use]
    pub fn summed(rounds: u64) -> u64 {
        let mut sum = 0_u64;
        for round in 0..rounds {
            sum = sum.wrapping_add(black_box(round));
        }
        sum
    }
}
