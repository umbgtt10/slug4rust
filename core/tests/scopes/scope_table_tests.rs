// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::run::run_failure::RunFailure;
use slug4rust::scopes::scope_key::ScopeKey;
use slug4rust::scopes::scope_table::ScopeTable;
use slug4rust::scopes::trampolines::Trampolines;

const fn key(name: &'static str, number: Option<u32>) -> ScopeKey {
    ScopeKey { name, number }
}

#[test]
fn slot_of_a_key_past_the_trampolines_is_refused() {
    // Arrange
    let mut table = ScopeTable::new();
    for number in 0..u32::try_from(Trampolines::SLOTS).expect("the slots fit a u32") {
        table
            .slot(key("node", Some(number)))
            .expect("a slot for every trampoline");
    }

    // Act
    let refused = table.slot(key("one", Some(256)));

    // Assert
    assert_eq!(
        refused,
        Err(RunFailure::TooManyScopes {
            scope: key("one", Some(256))
        })
    );
    assert_eq!(table.keys().len(), Trampolines::SLOTS);
}

#[test]
fn slot_of_a_key_seen_before_is_its_first_slot() {
    // Arrange
    let mut table = ScopeTable::new();
    let first = table.slot(key("node", Some(1)));

    // Act
    let again = table.slot(key("node", Some(1)));

    // Assert
    assert_eq!((first, again), (Ok(0), Ok(0)));
}

#[test]
fn slot_of_each_new_key_is_the_next_and_the_keys_keep_that_order() {
    // Arrange
    let mut table = ScopeTable::new();

    // Act
    let slots = [
        table.slot(key("node", Some(1))),
        table.slot(key("node", Some(2))),
        table.slot(key("store", None)),
    ];

    // Assert
    assert_eq!(slots, [Ok(0), Ok(1), Ok(2)]);
    assert_eq!(
        table.keys(),
        [
            key("node", Some(1)),
            key("node", Some(2)),
            key("store", None)
        ]
    );
}
