// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::callgrind::callgrind_failure::CallgrindFailure;
use crate::callgrind::cost_reader::CostReader;
use crate::callgrind::function_cost::FunctionCost;

// Callgrind's output file read for each function's instructions, its own and
// inclusive of what it calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallgrindCosts {
    functions: BTreeMap<String, FunctionCost>,
}

impl CallgrindCosts {
    pub fn parse(text: &str) -> Result<Self, CallgrindFailure> {
        let functions = text
            .lines()
            .enumerate()
            .try_fold(CostReader::new(), |reader, (index, line)| {
                reader.read(index, line)
            })?
            .finish()?;
        Ok(Self { functions })
    }

    #[must_use]
    pub fn inclusive(&self, name: &str) -> Option<u64> {
        self.functions.get(name).map(|cost| cost.own + cost.calls)
    }

    #[must_use]
    pub fn names(&self) -> Vec<&str> {
        self.functions.keys().map(String::as_str).collect()
    }

    #[must_use]
    pub fn own(&self, name: &str) -> Option<u64> {
        self.functions.get(name).map(|cost| cost.own)
    }
}
