// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::hint::black_box;

// A loop of known length, kept from being folded away: its count of
// instructions grows by the same amount with each round.
pub struct Work;

impl Work {
    // Bytes copied from the heap into a buffer on the stack: where the stack
    // starts decides how the copy aligns, and so how many instructions it
    // executes.
    #[inline(never)]
    #[must_use]
    pub fn copied(bytes: usize) -> u8 {
        let source = vec![7_u8; bytes];
        let mut stack = [0_u8; 4096];
        stack[..bytes].copy_from_slice(&source);
        black_box(&stack)[bytes - 1]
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
