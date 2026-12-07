// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use core::cell::Cell;
use core::cell::RefCell;
use slug4rust::scopes::trampolines::Trampolines;

#[test]
fn profile_runs_the_body_once() {
    // Arrange
    let runs = Cell::new(0);

    // Act
    Trampolines::profile(&|| runs.set(runs.get() + 1));

    // Assert
    assert_eq!(runs.get(), 1);
}

#[test]
fn scope_of_every_slot_runs_the_body_once() {
    // Arrange
    let runs = RefCell::new(Vec::new());

    // Act
    for slot in 0..Trampolines::SLOTS {
        Trampolines::scope(slot, &|| runs.borrow_mut().push(slot));
    }

    // Assert
    assert_eq!(runs.into_inner(), (0..256).collect::<Vec<_>>());
}
