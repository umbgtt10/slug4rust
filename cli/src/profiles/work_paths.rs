// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::path::Path;

use crate::profiles::profile_target::ProfileTarget;

const EXECUTABLE: &str = "slug";

// Where the subcommand works for one package, under cargo's target directory:
// a target directory of its own to build in, so the profile build's flags
// never invalidate the project's own build; the profile target's copy, `slug`,
// which every counted run starts from; and per profile the scope map,
// Callgrind's output and Valgrind's log.
pub struct WorkPaths {
    root: String,
    build: String,
    directory: String,
}

impl WorkPaths {
    #[must_use]
    pub fn new(target: &ProfileTarget) -> Self {
        let work = Path::new(&target.target_directory).join("slug4rust");
        Self {
            root: target.workspace_root.clone(),
            build: work.join("build").to_string_lossy().into_owned(),
            directory: work.join(&target.package).to_string_lossy().into_owned(),
        }
    }

    #[must_use]
    pub fn build(&self) -> String {
        self.build.clone()
    }

    #[must_use]
    pub fn costs(&self, profile: &str) -> String {
        self.file(&format!("{profile}.callgrind"))
    }

    #[must_use]
    pub fn directory(&self) -> String {
        self.directory.clone()
    }

    #[must_use]
    pub fn executable(&self) -> String {
        self.file(EXECUTABLE)
    }

    #[must_use]
    pub fn log(&self, profile: &str) -> String {
        self.file(&format!("{profile}.log"))
    }

    #[must_use]
    pub fn profiles(&self) -> String {
        self.file("profiles.json")
    }

    #[must_use]
    pub fn report_name(&self, profile: &str) -> String {
        format!("{profile}.json")
    }

    #[must_use]
    pub fn root(&self) -> String {
        self.root.clone()
    }

    #[must_use]
    pub fn scope_map(&self, profile: &str) -> String {
        self.file(&self.report_name(profile))
    }

    fn file(&self, name: &str) -> String {
        Path::new(&self.directory)
            .join(name)
            .to_string_lossy()
            .into_owned()
    }
}
