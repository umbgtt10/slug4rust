// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::report::mapped_scope::MappedScope;
use slug4rust::report::scope_map::ScopeMap;
use slug4rust::report::scope_map_json::ScopeMapJson;
use slug4rust_cli::profiles::scope_map_file::ScopeMapFile;
use slug4rust_cli::system::ports::unable::Unable;

fn nested() -> ScopeMap {
    ScopeMap {
        profile: String::from("nested"),
        seed: 2026,
        failure: None,
        scopes: vec![
            MappedScope {
                name: String::from("outer"),
                number: None,
                parent: None,
            },
            MappedScope {
                name: String::from("node"),
                number: Some(3),
                parent: Some(0),
            },
        ],
    }
}

#[test]
fn read_of_a_map_of_an_unknown_version_fails() {
    // Arrange
    let text = ScopeMapJson::write(&[nested()]).replace(r#""version": 1"#, r#""version": 4"#);

    // Act
    let maps = ScopeMapFile::read(&text);

    // Assert
    assert_eq!(
        maps,
        Err(Unable::UnreadableReport(String::from(
            "it is version 4; this slug4rust reads version 1"
        )))
    );
}

#[test]
fn read_of_a_map_whose_slots_are_out_of_order_fails() {
    // Arrange
    let text = ScopeMapJson::write(&[nested()]).replace(r#""slot": 1"#, r#""slot": 5"#);

    // Act
    let maps = ScopeMapFile::read(&text);

    // Assert
    assert_eq!(
        maps,
        Err(Unable::UnreadableReport(String::from(
            "profile nested lists slot 5 where slot 1 belongs"
        )))
    );
}

#[test]
fn read_of_text_that_is_not_json_fails() {
    // Arrange & Act
    let maps = ScopeMapFile::read("not json");

    // Assert
    assert!(matches!(maps, Err(Unable::UnreadableReport(_))), "{maps:?}");
}

#[test]
fn read_of_what_a_profile_target_wrote_is_its_maps() {
    // Arrange
    let failed = ScopeMap {
        profile: String::from("reopened"),
        seed: 7,
        failure: Some(String::from("scope `outer` is opened inside itself")),
        scopes: Vec::new(),
    };
    let text = ScopeMapJson::write(&[nested(), failed.clone()]);

    // Act
    let maps = ScopeMapFile::read(&text);

    // Assert
    assert_eq!(maps, Ok(vec![nested(), failed]));
}
