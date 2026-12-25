// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::profiles::scope_map_file::ScopeMapFile;
use crate::profiles::work_paths::WorkPaths;
use crate::system::ports::command_runner::CommandRunner;
use crate::system::ports::file_store::FileStore;
use crate::system::ports::invocation::Invocation;
use crate::system::ports::store_failure::StoreFailure;
use crate::system::ports::unable::Unable;

const PROFILE: &str = "SLUG4RUST_PROFILE";
const REPORT: &str = "SLUG4RUST_REPORT";

// The profiles to count: the profile target run once natively -- every
// profile, or the one named -- and the profiles its scope maps name. A run
// that failed is found here, in seconds, rather than under Valgrind. A map
// left by an earlier run is removed first, so it is never read as this one's.
pub struct ProfileLister<'a> {
    runner: &'a dyn CommandRunner,
    files: &'a dyn FileStore,
}

impl<'a> ProfileLister<'a> {
    #[must_use]
    pub fn new(runner: &'a dyn CommandRunner, files: &'a dyn FileStore) -> Self {
        Self { runner, files }
    }

    pub fn list(
        &self,
        paths: &WorkPaths,
        executable: &str,
        profile: Option<&str>,
    ) -> Result<Vec<String>, Unable> {
        let report = paths.profiles();
        self.files.remove(&report).map_err(Self::unreadable)?;
        let mut environment = vec![(String::from(REPORT), report.clone())];
        if let Some(profile) = profile {
            environment.push((String::from(PROFILE), String::from(profile)));
        }
        let code = self
            .runner
            .run(&Invocation {
                program: String::from(executable),
                arguments: Vec::new(),
                directory: Some(paths.root()),
                environment,
                shows_errors: true,
                clears_environment: false,
            })?
            .code;
        let failed = Unable::Failed {
            command: String::from(executable),
            code,
        };
        let Some(text) = self.files.read(&report).map_err(Self::unreadable)? else {
            return Err(if code == Some(0) {
                Unable::NotWritten(report)
            } else {
                failed
            });
        };
        let maps = ScopeMapFile::read(&text)?;
        if let Some((map, failure)) = maps
            .iter()
            .find_map(|map| map.failure.as_ref().map(|failure| (map, failure)))
        {
            return Err(Unable::NotMeasured {
                profile: map.profile.clone(),
                status: failure.clone(),
            });
        }
        if code != Some(0) {
            return Err(failed);
        }
        Ok(maps.into_iter().map(|map| map.profile).collect())
    }

    fn unreadable(failure: StoreFailure) -> Unable {
        let StoreFailure { path, reason } = failure;
        Unable::UnreadableReport(format!("{path}: {reason}"))
    }
}
