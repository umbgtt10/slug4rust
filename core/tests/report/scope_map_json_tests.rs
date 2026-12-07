// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::report::scope_map::ScopeMap;
use slug4rust::report::scope_map_json::ScopeMapJson;
use slug4rust::run::run_failure::RunFailure;
use slug4rust::scopes::scope_key::ScopeKey;

#[test]
fn write_of_maps_lists_each_profile_its_failure_and_its_slots() {
    // Arrange
    let maps = [
        ScopeMap {
            profile: "nested",
            seed: 2026,
            failure: None,
            scopes: vec![
                ScopeKey {
                    name: "outer",
                    number: None,
                },
                ScopeKey {
                    name: "inner",
                    number: Some(1),
                },
            ],
        },
        ScopeMap {
            profile: "reopened",
            seed: 1,
            failure: Some(RunFailure::ScopeReopened {
                scope: ScopeKey {
                    name: "outer",
                    number: None,
                },
            }),
            scopes: vec![ScopeKey {
                name: "outer",
                number: None,
            }],
        },
    ];

    // Act
    let text = ScopeMapJson::write(&maps);

    // Assert
    assert_eq!(
        text,
        "{\n  \"version\": 1,\n  \"profiles\": [\n    {\n      \"profile\": \"nested\",\n      \"seed\": 2026,\n      \"failure\": null,\n      \"scopes\": [\n        {\n          \"slot\": 0,\n          \"name\": \"outer\",\n          \"number\": null\n        },\n        {\n          \"slot\": 1,\n          \"name\": \"inner\",\n          \"number\": 1\n        }\n      ]\n    },\n    {\n      \"profile\": \"reopened\",\n      \"seed\": 1,\n      \"failure\": \"scope `outer` is opened inside itself, which Callgrind would count twice\",\n      \"scopes\": [\n        {\n          \"slot\": 0,\n          \"name\": \"outer\",\n          \"number\": null\n        }\n      ]\n    }\n  ]\n}\n"
    );
}

#[test]
fn write_of_no_profile_is_an_empty_list() {
    // Arrange & Act
    let text = ScopeMapJson::write(&[]);

    // Assert
    assert_eq!(text, "{\n  \"version\": 1,\n  \"profiles\": []\n}\n");
}
