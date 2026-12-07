// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::callgrind::callgrind_failure::CallgrindFailure;
use slug4rust::callgrind::cost_reader::CostReader;
use slug4rust::callgrind::function_cost::FunctionCost;

fn read(lines: &[&'static str]) -> Result<CostReader<'static>, CallgrindFailure> {
    lines
        .iter()
        .enumerate()
        .try_fold(CostReader::new(), |reader, (index, line)| {
            reader.read(index, line)
        })
}

#[test]
fn finish_counts_a_call_s_line_to_the_caller_s_calls() {
    // Arrange
    let reader = read(&["events: Ir", "fn=main", "0 4", "calls=1 0", "0 20", "0 1"])
        .expect("well-formed lines");

    // Act
    let functions = reader.finish();

    // Assert
    assert_eq!(
        functions.map(|found| found.into_iter().collect::<Vec<_>>()),
        Ok(vec![(
            String::from("main"),
            FunctionCost { own: 5, calls: 20 }
        )])
    );
}

#[test]
fn finish_of_lines_naming_no_events_is_refused() {
    // Arrange
    let reader = read(&["positions: line", "fn=main"]).expect("no cost line to refuse yet");

    // Act
    let refused = reader.finish();

    // Assert
    assert_eq!(refused, Err(CallgrindFailure::NoInstructions));
}

#[test]
fn read_of_a_cost_before_the_events_are_named_is_refused() {
    // Arrange & Act
    let refused = read(&["fn=main", "0 4"]).map(CostReader::finish);

    // Assert
    assert_eq!(refused, Err(CallgrindFailure::NoInstructions));
}

#[test]
fn read_of_a_cost_missing_its_instructions_counts_none() {
    // Arrange
    let reader = read(&["events: Dr Ir", "fn=main", "0 3"]).expect("well-formed lines");

    // Act
    let functions = reader.finish();

    // Assert
    assert_eq!(
        functions.map(|found| found.into_iter().collect::<Vec<_>>()),
        Ok(vec![(
            String::from("main"),
            FunctionCost { own: 0, calls: 0 }
        )])
    );
}
