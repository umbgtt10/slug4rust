// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::callgrind::callgrind_costs::CallgrindCosts;
use crate::callgrind::join_failure::JoinFailure;
use crate::callgrind::trampoline_symbol::TrampolineSymbol;
use crate::report::mapped_scope::MappedScope;
use crate::report::scope_map::ScopeMap;

// A run's figures: the profile trampoline's inclusive count is the profile's;
// each scope's trampoline's is the scope's, and less its children's, its own;
// the profile's less its outermost scopes' is outside every scope.
pub struct FigureJoin;

impl FigureJoin {
    const OUTSIDE: &'static str = "(outside scopes)";

    pub fn figures(
        map: &ScopeMap,
        costs: &CallgrindCosts,
    ) -> Result<BTreeMap<String, u64>, JoinFailure> {
        let names = costs.names();
        let total = names
            .iter()
            .find(|name| TrampolineSymbol::is_profile(name))
            .and_then(|name| costs.inclusive(name))
            .ok_or(JoinFailure::ProfileNotCounted)?;
        let counts = map
            .scopes
            .iter()
            .enumerate()
            .map(|(slot, scope)| Self::counted(slot, scope, &names, costs))
            .collect::<Result<Vec<u64>, JoinFailure>>()?;
        let mut figures = BTreeMap::new();
        figures.insert(String::from("instructions"), total);
        for (slot, scope) in map.scopes.iter().enumerate() {
            let label = Self::label(scope);
            let own = counts[slot]
                .checked_sub(Self::inside(map, &counts, Some(slot)))
                .ok_or_else(|| JoinFailure::CountsDisagree {
                    scope: label.clone(),
                })?;
            figures.insert(format!("scopes.{label}.instructions"), counts[slot]);
            figures.insert(format!("scopes.{label}.own_instructions"), own);
        }
        let outside = total
            .checked_sub(Self::inside(map, &counts, None))
            .ok_or_else(|| JoinFailure::CountsDisagree {
                scope: String::from(Self::OUTSIDE),
            })?;
        figures.insert(format!("scopes.{}.instructions", Self::OUTSIDE), outside);
        Ok(figures)
    }

    fn counted(
        slot: usize,
        scope: &MappedScope,
        names: &[&str],
        costs: &CallgrindCosts,
    ) -> Result<u64, JoinFailure> {
        let label = Self::label(scope);
        let trampolines: Vec<&&str> = names
            .iter()
            .filter(|name| TrampolineSymbol::scope_slot(name) == Some(slot))
            .collect();
        if trampolines
            .iter()
            .any(|name| TrampolineSymbol::is_recursion(name))
        {
            return Err(JoinFailure::ScopeRecursed { scope: label });
        }
        trampolines
            .first()
            .and_then(|name| costs.inclusive(name))
            .ok_or(JoinFailure::ScopeNotCounted { scope: label })
    }

    // The counts of the scopes opened directly inside `parent`, or of the
    // outermost scopes where it is none.
    fn inside(map: &ScopeMap, counts: &[u64], parent: Option<usize>) -> u64 {
        map.scopes
            .iter()
            .zip(counts)
            .filter(|(scope, _)| scope.parent == parent)
            .map(|(_, count)| count)
            .sum()
    }

    fn label(scope: &MappedScope) -> String {
        scope.number.map_or_else(
            || scope.name.clone(),
            |number| format!("{} {number}", scope.name),
        )
    }
}
