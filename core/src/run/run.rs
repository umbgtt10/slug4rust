// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::Cell;
use core::cell::RefCell;

use crate::report::mapped_scope::MappedScope;
use crate::run::run_failure::RunFailure;
use crate::run::scope_key::ScopeKey;
use crate::run::scope_table::ScopeTable;
use crate::run::trampolines::Trampolines;

// A profile's run: its name and seed, and the scopes it opens, each body run
// in its scope's trampoline. A scope that cannot be counted -- reopened inside
// itself, named with a `.`, past the table, or inside another scope than it
// first was -- still runs its body, so the profile completes; the run keeps
// the first such failure for the report. Each scope keeps the parent it was
// first opened inside, so its own count is its count less its children's.
// Its clones share its scopes: a harness that must own what it measures
// through -- a cluster's instruments, kept past the profile's borrow -- holds
// a clone, and every scope it opens is the run's.
#[derive(Clone)]
pub struct Run {
    profile: &'static str,
    seed: u64,
    table: Rc<RefCell<ScopeTable>>,
    open: Rc<RefCell<Vec<usize>>>,
    parents: Rc<RefCell<Vec<Option<usize>>>>,
    failure: Rc<Cell<Option<RunFailure>>>,
}

impl Run {
    #[must_use]
    pub fn new(profile: &'static str, seed: u64) -> Self {
        Self {
            profile,
            seed,
            table: Rc::new(RefCell::new(ScopeTable::new())),
            open: Rc::new(RefCell::new(Vec::new())),
            parents: Rc::new(RefCell::new(Vec::new())),
            failure: Rc::new(Cell::new(None)),
        }
    }

    #[must_use]
    pub fn failure(&self) -> Option<RunFailure> {
        self.failure.get()
    }

    // Each scope by slot, with the slot of the scope it is opened inside.
    #[must_use]
    pub fn mapped(&self) -> Vec<MappedScope> {
        let parents = self.parents.borrow();
        self.table
            .borrow()
            .keys()
            .iter()
            .zip(parents.iter())
            .map(|(key, parent)| MappedScope {
                name: String::from(key.name),
                number: key.number,
                parent: *parent,
            })
            .collect()
    }

    #[must_use]
    pub const fn profile(&self) -> &'static str {
        self.profile
    }

    pub fn scope<R>(&self, name: &'static str, body: impl FnOnce() -> R) -> R {
        self.within(ScopeKey { name, number: None }, body)
    }

    pub fn scope_numbered<R>(
        &self,
        name: &'static str,
        number: u32,
        body: impl FnOnce() -> R,
    ) -> R {
        self.within(
            ScopeKey {
                name,
                number: Some(number),
            },
            body,
        )
    }

    #[must_use]
    pub fn scopes(&self) -> Vec<ScopeKey> {
        self.table.borrow().keys().to_vec()
    }

    #[must_use]
    pub const fn seed(&self) -> u64 {
        self.seed
    }

    fn failed(&self, failure: RunFailure) {
        if self.failure.get().is_none() {
            self.failure.set(Some(failure));
        }
    }

    // The slot the scope runs in, now open; or the failure that keeps it from
    // being counted.
    fn opened(&self, key: ScopeKey) -> Result<usize, RunFailure> {
        if key.name.contains('.') {
            return Err(RunFailure::DotInName { scope: key });
        }
        let slot = self.table.borrow_mut().slot(key)?;
        let mut open = self.open.borrow_mut();
        if open.contains(&slot) {
            return Err(RunFailure::ScopeReopened { scope: key });
        }
        let parent = open.last().copied();
        let mut parents = self.parents.borrow_mut();
        match parents.get(slot) {
            None => parents.push(parent),
            Some(first) if *first != parent => return Err(RunFailure::ScopeMoved { scope: key }),
            Some(_) => {}
        }
        open.push(slot);
        Ok(slot)
    }

    fn within<R>(&self, key: ScopeKey, body: impl FnOnce() -> R) -> R {
        let slot = match self.opened(key) {
            Ok(slot) => slot,
            Err(failure) => {
                self.failed(failure);
                return body();
            }
        };
        let pending = Cell::new(Some(body));
        let value = Cell::new(None);
        Trampolines::scope(slot, &|| value.set(pending.take().map(|run| run())));
        self.open.borrow_mut().pop();
        value.into_inner().expect("a trampoline runs its body")
    }
}
