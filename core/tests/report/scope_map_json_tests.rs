// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::report::mapped_scope::MappedScope;
use slug4rust::report::scope_map::ScopeMap;
use slug4rust::report::scope_map_json::ScopeMapJson;

#[test]
fn write_of_maps_lists_each_profile_its_failure_and_its_slots() {
    // Arrange
    let maps = [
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
                    name: String::from("inner"),
                    number: Some(1),
                    parent: Some(0),
                },
            ],
        },
        ScopeMap {
            profile: String::from("reopened"),
            seed: 1,
            failure: Some(String::from(
                "scope `outer` is opened inside itself, which Callgrind would count twice",
            )),
            scopes: vec![MappedScope {
                name: String::from("outer"),
                number: None,
                parent: None,
            }],
        },
    ];

    // Act
    let text = ScopeMapJson::write(&maps);

    // Assert
    assert_eq!(
        text,
        "{\n  \"version\": 1,\n  \"profiles\": [\n    {\n      \"profile\": \"nested\",\n      \"seed\": 2026,\n      \"failure\": null,\n      \"scopes\": [\n        {\n          \"slot\": 0,\n          \"name\": \"outer\",\n          \"number\": null,\n          \"parent\": null\n        },\n        {\n          \"slot\": 1,\n          \"name\": \"inner\",\n          \"number\": 1,\n          \"parent\": 0\n        }\n      ]\n    },\n    {\n      \"profile\": \"reopened\",\n      \"seed\": 1,\n      \"failure\": \"scope `outer` is opened inside itself, which Callgrind would count twice\",\n      \"scopes\": [\n        {\n          \"slot\": 0,\n          \"name\": \"outer\",\n          \"number\": null,\n          \"parent\": null\n        }\n      ]\n    }\n  ]\n}\n"
    );
}

#[test]
fn write_of_no_profile_is_an_empty_list() {
    // Arrange & Act
    let text = ScopeMapJson::write(&[]);

    // Assert
    assert_eq!(text, "{\n  \"version\": 1,\n  \"profiles\": []\n}\n");
}
