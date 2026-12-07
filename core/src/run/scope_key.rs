// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use core::fmt;

// A scope's name, and its number where one name is opened for several -- a
// node of a cluster, `node 3`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScopeKey {
    pub name: &'static str,
    pub number: Option<u32>,
}

impl fmt::Display for ScopeKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.number {
            Some(number) => write!(formatter, "{} {number}", self.name),
            None => write!(formatter, "{}", self.name),
        }
    }
}
