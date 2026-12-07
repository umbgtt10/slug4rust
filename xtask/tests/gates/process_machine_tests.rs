// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::env::consts::OS;
use std::env::var;
use xtask::gates::machine::Machine;
use xtask::gates::process_machine::ProcessMachine;

#[test]
fn operating_system_is_the_one_this_was_built_for() {
    // Arrange & Act
    let operating_system = ProcessMachine.operating_system();

    // Assert
    assert_eq!(operating_system, OS);
}

#[test]
fn variable_not_set_is_none_and_one_set_is_its_value() {
    // Arrange & Act
    let variables = (
        ProcessMachine.variable("SLUG4RUST_NO_SUCH_VARIABLE"),
        ProcessMachine.variable("PATH"),
    );

    // Assert
    assert_eq!(variables, (None, var("PATH").ok()));
}
