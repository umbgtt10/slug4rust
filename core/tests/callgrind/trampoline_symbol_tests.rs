// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::callgrind::trampoline_symbol::TrampolineSymbol;

const PROFILE: &str =
    "_RNvMNtNtCshs5SA8OStZx_9slug4rust6scopes11trampolinesNtB2_11Trampolines18profile_trampoline";

fn scope(hex: &str) -> String {
    format!(
        "_RINvMNtNtCshs5SA8OStZx_9slug4rust6scopes11trampolinesNtB3_11Trampolines16scope_trampolineKj{hex}_EB7_"
    )
}

#[test]
fn is_profile_of_the_profile_trampoline_is_true_and_of_others_false() {
    // Arrange & Act
    let found = (
        TrampolineSymbol::is_profile(PROFILE),
        TrampolineSymbol::is_profile(&scope("0")),
        TrampolineSymbol::is_profile("_RNvCs1_7measured18profile_trampoline"),
    );

    // Assert
    assert_eq!(found, (true, false, false));
}

#[test]
fn is_profile_of_the_profile_trampoline_llvm_renamed_is_true() {
    // Arrange
    let renamed = format!("{PROFILE}.llvm.154485844969345484");

    // Act
    let found = TrampolineSymbol::is_profile(&renamed);

    // Assert
    assert!(found);
}

#[test]
fn is_recursion_of_a_name_callgrind_marks_as_a_deeper_call_is_true() {
    // Arrange & Act
    let found = (
        TrampolineSymbol::is_recursion(&format!("{}'2", scope("0"))),
        TrampolineSymbol::is_recursion(&scope("0")),
    );

    // Assert
    assert_eq!(found, (true, false));
}

#[test]
fn scope_slot_of_a_scope_trampoline_is_its_hexadecimal_slot() {
    // Arrange & Act
    let slots = [
        TrampolineSymbol::scope_slot(&scope("0")),
        TrampolineSymbol::scope_slot(&scope("2")),
        TrampolineSymbol::scope_slot(&scope("1f")),
        TrampolineSymbol::scope_slot(&scope("ff")),
    ];

    // Assert
    assert_eq!(slots, [Some(0), Some(2), Some(31), Some(255)]);
}

#[test]
fn scope_slot_of_a_scope_trampoline_llvm_renamed_is_its_slot() {
    // Arrange
    let renamed = format!("{}.llvm.5121987654321", scope("1f"));

    // Act
    let slot = TrampolineSymbol::scope_slot(&renamed);

    // Assert
    assert_eq!(slot, Some(31));
}

#[test]
fn scope_slot_of_any_other_function_is_none() {
    // Arrange & Act
    let slots = [
        TrampolineSymbol::scope_slot(PROFILE),
        TrampolineSymbol::scope_slot("_RNvCs1_7measured4work"),
        TrampolineSymbol::scope_slot("_RINvCs1_7measured16scope_trampolineKj2_EB2_"),
        TrampolineSymbol::scope_slot(&scope("zz")),
    ];

    // Assert
    assert_eq!(slots, [None, None, None, None]);
}
