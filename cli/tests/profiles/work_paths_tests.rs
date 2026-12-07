// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::sample::work_path;
use slug4rust_cli::profiles::profile_target::ProfileTarget;
use slug4rust_cli::profiles::work_paths::WorkPaths;
use std::path::Path;

fn paths() -> WorkPaths {
    WorkPaths::new(&ProfileTarget {
        package: String::from("measured"),
        workspace_root: String::from("/w"),
        target_directory: String::from("/w/target"),
    })
}

#[test]
fn build_is_a_target_directory_of_its_own() {
    // Arrange
    let paths = paths();

    // Act
    let build = paths.build();

    // Assert
    assert_eq!(
        build,
        Path::new("/w/target")
            .join("slug4rust")
            .join("build")
            .to_string_lossy()
    );
}

#[test]
fn directory_is_the_package_s_under_the_target_directory() {
    // Arrange
    let paths = paths();

    // Act
    let directory = paths.directory();

    // Assert
    assert_eq!(
        directory,
        Path::new("/w/target")
            .join("slug4rust")
            .join("measured")
            .to_string_lossy()
    );
}

#[test]
fn files_of_a_profile_are_named_after_it_in_the_directory() {
    // Arrange
    let paths = paths();

    // Act
    let files = [
        paths.costs("loop"),
        paths.executable(),
        paths.log("loop"),
        paths.profiles(),
        paths.scope_map("loop"),
    ];

    // Assert
    assert_eq!(
        files,
        [
            work_path("loop.callgrind"),
            work_path("slug"),
            work_path("loop.log"),
            work_path("profiles.json"),
            work_path("loop.json"),
        ]
    );
}

#[test]
fn report_name_of_a_profile_is_its_scope_map_s_name_in_the_directory() {
    // Arrange
    let paths = paths();

    // Act
    let name = paths.report_name("loop");

    // Assert
    assert_eq!(name, "loop.json");
    assert_eq!(paths.scope_map("loop"), work_path(&name));
}

#[test]
fn root_is_the_workspace_s() {
    // Arrange
    let paths = paths();

    // Act
    let root = paths.root();

    // Assert
    assert_eq!(root, "/w");
}
