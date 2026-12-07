// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeMap;
use alloc::string::String;

use crate::callgrind::callgrind_failure::CallgrindFailure;
use crate::callgrind::function_cost::FunctionCost;

// Callgrind's output read a line at a time: a `fn=` line names the function the
// cost lines after it are counted to; a `calls=` line says the next cost line
// is a call's, counted inclusive of the callee. A cost line is its positions,
// then its events in the order `events:` names them, trailing zeros left out;
// only `Ir` is read.
pub struct CostReader<'a> {
    functions: BTreeMap<String, FunctionCost>,
    positions: usize,
    instructions: Option<usize>,
    current: Option<&'a str>,
    call: bool,
}

impl<'a> CostReader<'a> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            functions: BTreeMap::new(),
            positions: 1,
            instructions: None,
            current: None,
            call: false,
        }
    }

    pub fn finish(self) -> Result<BTreeMap<String, FunctionCost>, CallgrindFailure> {
        self.instructions.ok_or(CallgrindFailure::NoInstructions)?;
        Ok(self.functions)
    }

    pub fn read(mut self, index: usize, line: &'a str) -> Result<Self, CallgrindFailure> {
        if let Some(named) = line.strip_prefix("positions:") {
            self.positions = named.split_whitespace().count();
        } else if let Some(named) = line.strip_prefix("events:") {
            self.instructions = named.split_whitespace().position(|event| event == "Ir");
        } else if let Some(name) = line.strip_prefix("fn=") {
            self.current = Some(name);
            self.call = false;
        } else if line.starts_with("calls=") {
            self.call = true;
        } else if Self::is_cost(line) {
            self.counted(index, line)?;
        }
        Ok(self)
    }

    fn counted(&mut self, index: usize, line: &str) -> Result<(), CallgrindFailure> {
        let column = self.instructions.ok_or(CallgrindFailure::NoInstructions)?;
        let count = line
            .split_whitespace()
            .nth(self.positions + column)
            .map_or(Some(0), |text| text.parse().ok())
            .ok_or(CallgrindFailure::MalformedCost { line: index + 1 })?;
        if let Some(name) = self.current {
            let cost = self.functions.entry(String::from(name)).or_default();
            if self.call {
                cost.calls += count;
            } else {
                cost.own += count;
            }
        }
        self.call = false;
        Ok(())
    }

    fn is_cost(line: &str) -> bool {
        line.starts_with(|first: char| first.is_ascii_digit() || matches!(first, '+' | '-' | '*'))
    }
}

impl Default for CostReader<'_> {
    fn default() -> Self {
        Self::new()
    }
}
