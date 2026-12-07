// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::callgrind::callgrind_costs::CallgrindCosts;
use slug4rust::callgrind::callgrind_failure::CallgrindFailure;

const TWO_FUNCTIONS: &str = "# callgrind format\nversion: 1\npositions: line\nevents: Ir\nsummary: 30\n\nfn=main\n0 4\n3 1\ncfn=work\ncalls=2 0\n0 20\n0 5\n\nfn=work\n0 20\n";

#[test]
fn inclusive_of_a_caller_is_its_own_cost_and_its_calls() {
    // Arrange
    let costs = CallgrindCosts::parse(TWO_FUNCTIONS).expect("a well-formed file");

    // Act
    let inclusive = (costs.inclusive("main"), costs.inclusive("work"));

    // Assert
    assert_eq!(inclusive, (Some(30), Some(20)));
}

#[test]
fn inclusive_of_a_function_the_file_does_not_name_is_none() {
    // Arrange
    let costs = CallgrindCosts::parse(TWO_FUNCTIONS).expect("a well-formed file");

    // Act
    let inclusive = costs.inclusive("elsewhere");

    // Assert
    assert_eq!(inclusive, None);
}

#[test]
fn names_lists_every_function_once() {
    // Arrange
    let costs = CallgrindCosts::parse(TWO_FUNCTIONS).expect("a well-formed file");

    // Act
    let names = costs.names();

    // Assert
    assert_eq!(names, ["main", "work"]);
}

#[test]
fn own_of_a_function_named_twice_sums_both_parts() {
    // Arrange
    let costs = CallgrindCosts::parse(
        "events: Ir\nfn=work\n0 3\nfl=other.rs\nfn=main\n0 1\nfn=work\n0 4\n",
    )
    .expect("a well-formed file");

    // Act
    let own = costs.own("work");

    // Assert
    assert_eq!(own, Some(7));
}

#[test]
fn parse_of_a_cost_line_that_is_not_a_number_is_refused_at_its_line() {
    // Arrange & Act
    let refused = CallgrindCosts::parse("events: Ir\nfn=main\n0 four\n");

    // Assert
    assert_eq!(refused, Err(CallgrindFailure::MalformedCost { line: 3 }));
}

#[test]
fn parse_of_a_file_counting_no_instructions_is_refused() {
    // Arrange & Act
    let refused = (
        CallgrindCosts::parse("positions: line\nfn=main\n0 4\n"),
        CallgrindCosts::parse("events: Dr Dw\nfn=main\n0 4 2\n"),
    );

    // Assert
    assert_eq!(
        refused,
        (
            Err(CallgrindFailure::NoInstructions),
            Err(CallgrindFailure::NoInstructions)
        )
    );
}

#[test]
fn parse_of_a_recorded_run_reads_every_trampoline() {
    // Arrange
    let text = include_str!("data/nested.callgrind");

    // Act
    let costs = CallgrindCosts::parse(text).expect("Callgrind's own file");

    // Assert
    assert_eq!(costs.names().len(), 383);
    assert!(
        costs
            .names()
            .iter()
            .any(|name| name.ends_with("18profile_trampoline"))
    );
}

#[test]
fn parse_reads_instructions_from_their_column_among_other_events_and_positions() {
    // Arrange
    let text = "positions: instr line\nevents: Dr Ir Dw\nfn=main\n0x10 7 2 11 3\n";

    // Act
    let costs = CallgrindCosts::parse(text).expect("a well-formed file");

    // Assert
    assert_eq!(costs.own("main"), Some(11));
}
