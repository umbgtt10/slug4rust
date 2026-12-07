// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::callgrind::callgrind_costs::CallgrindCosts;
use slug4rust::callgrind::figure_join::FigureJoin;
use slug4rust::callgrind::join_failure::JoinFailure;
use slug4rust::report::mapped_scope::MappedScope;
use slug4rust::report::scope_map::ScopeMap;

const PROFILE: &str =
    "_RNvMNtNtCshs5SA8OStZx_9slug4rust6scopes11trampolinesNtB2_11Trampolines18profile_trampoline";

fn figures(pairs: &[(&str, u64)]) -> Vec<(String, u64)> {
    pairs
        .iter()
        .map(|(path, value)| (String::from(*path), *value))
        .collect()
}

fn map(scopes: Vec<MappedScope>) -> ScopeMap {
    ScopeMap {
        profile: String::from("nested"),
        seed: 2026,
        failure: None,
        scopes,
    }
}

fn mapped(name: &str, number: Option<u32>, parent: Option<usize>) -> MappedScope {
    MappedScope {
        name: String::from(name),
        number,
        parent,
    }
}

fn scope(slot: usize) -> String {
    format!(
        "_RINvMNtNtCshs5SA8OStZx_9slug4rust6scopes11trampolinesNtB3_11Trampolines16scope_trampolineKj{slot:x}_EB7_"
    )
}

#[test]
fn figures_of_a_recorded_run_are_its_scopes_inclusive_own_and_outside() {
    // Arrange
    let costs =
        CallgrindCosts::parse(include_str!("data/nested.callgrind")).expect("Callgrind's own file");
    let map = map(vec![
        mapped("outer", None, None),
        mapped("inner", None, Some(0)),
    ]);

    // Act
    let figures_found =
        FigureJoin::figures(&map, &costs).map(|found| found.into_iter().collect::<Vec<_>>());

    // Assert
    assert_eq!(
        figures_found,
        Ok(figures(&[
            ("instructions", 8_729),
            ("scopes.(outside scopes).instructions", 922),
            ("scopes.inner.instructions", 2_527),
            ("scopes.inner.own_instructions", 2_527),
            ("scopes.outer.instructions", 7_807),
            ("scopes.outer.own_instructions", 5_280),
        ]))
    );
}

#[test]
fn figures_of_numbered_scopes_name_each_by_its_number() {
    // Arrange
    let text = format!(
        "events: Ir\nfn={PROFILE}\n0 1\ncfn={}\ncalls=1 0\n0 10\ncfn={}\ncalls=1 0\n0 20\nfn={}\n0 10\nfn={}\n0 20\n",
        scope(0),
        scope(1),
        scope(0),
        scope(1)
    );
    let costs = CallgrindCosts::parse(&text).expect("a well-formed file");
    let map = map(vec![
        mapped("node", Some(1), None),
        mapped("node", Some(2), None),
    ]);

    // Act
    let figures_found =
        FigureJoin::figures(&map, &costs).map(|found| found.into_iter().collect::<Vec<_>>());

    // Assert
    assert_eq!(
        figures_found,
        Ok(figures(&[
            ("instructions", 31),
            ("scopes.(outside scopes).instructions", 1),
            ("scopes.node 1.instructions", 10),
            ("scopes.node 1.own_instructions", 10),
            ("scopes.node 2.instructions", 20),
            ("scopes.node 2.own_instructions", 20),
        ]))
    );
}

#[test]
fn figures_where_a_trampoline_recursed_are_refused_naming_its_scope() {
    // Arrange
    let costs = CallgrindCosts::parse(&format!(
        "events: Ir\nfn={PROFILE}\n0 1\nfn={}\n0 5\nfn={}'2\n0 2\n",
        scope(0),
        scope(0)
    ))
    .expect("a well-formed file");

    // Act
    let refused = FigureJoin::figures(&map(vec![mapped("outer", None, None)]), &costs);

    // Assert
    assert_eq!(
        refused,
        Err(JoinFailure::ScopeRecursed {
            scope: String::from("outer")
        })
    );
}

#[test]
fn figures_whose_children_count_more_than_their_parent_are_refused() {
    // Arrange
    let costs = CallgrindCosts::parse(&format!(
        "events: Ir\nfn={PROFILE}\n0 1\nfn={}\n0 5\nfn={}\n0 9\n",
        scope(0),
        scope(1)
    ))
    .expect("a well-formed file");

    // Act
    let refused = FigureJoin::figures(
        &map(vec![
            mapped("outer", None, None),
            mapped("inner", None, Some(0)),
        ]),
        &costs,
    );

    // Assert
    assert_eq!(
        refused,
        Err(JoinFailure::CountsDisagree {
            scope: String::from("outer")
        })
    );
}

#[test]
fn figures_without_a_scope_s_trampoline_are_refused_naming_it() {
    // Arrange
    let costs = CallgrindCosts::parse(&format!("events: Ir\nfn={PROFILE}\n0 4\n"))
        .expect("a well-formed file");

    // Act
    let refused = FigureJoin::figures(&map(vec![mapped("node", Some(3), None)]), &costs);

    // Assert
    assert_eq!(
        refused,
        Err(JoinFailure::ScopeNotCounted {
            scope: String::from("node 3")
        })
    );
}

#[test]
fn figures_without_the_profile_trampoline_are_refused() {
    // Arrange
    let costs = CallgrindCosts::parse("events: Ir\nfn=main\n0 4\n").expect("a well-formed file");

    // Act
    let refused = FigureJoin::figures(&map(Vec::new()), &costs);

    // Assert
    assert_eq!(refused, Err(JoinFailure::ProfileNotCounted));
}
