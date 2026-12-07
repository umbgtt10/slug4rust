// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::env::consts::OS;
use xtask::gates::machine::Machine;
use xtask::gates::process_machine::ProcessMachine;

#[test]
fn operating_system_is_the_one_this_was_built_for() {
    // Arrange & Act
    let operating_system = ProcessMachine.operating_system();

    // Assert
    assert_eq!(operating_system, OS);
}
