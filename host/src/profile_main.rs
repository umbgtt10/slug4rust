// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::process::ExitCode;

use slug4rust::profiles::profile::Profile;
use slug4rust::profiles::profile_runner::ProfileRunner;
use slug4rust::report::scope_map::ScopeMap;
use slug4rust::report::scope_map_json::ScopeMapJson;

use crate::environment::Environment;
use crate::report_sink::ReportSink;

const PROFILE: &str = "SLUG4RUST_PROFILE";
const REPORT: &str = "SLUG4RUST_REPORT";
const UNABLE: u8 = 2;

// A profile target's `main`: the profile SLUG4RUST_PROFILE names, or every
// profile, each run in its trampolines, and their scope maps written to the
// file SLUG4RUST_REPORT names. Exits 2 when a run failed, after writing.
pub struct ProfileMain {
    profiles: &'static [Profile],
    environment: &'static dyn Environment,
    sink: &'static dyn ReportSink,
}

impl ProfileMain {
    #[must_use]
    pub fn new(
        profiles: &'static [Profile],
        environment: &'static dyn Environment,
        sink: &'static dyn ReportSink,
    ) -> Self {
        Self {
            profiles,
            environment,
            sink,
        }
    }

    pub fn run(&self) -> ExitCode {
        match self.reported() {
            Ok(true) => ExitCode::SUCCESS,
            Ok(false) => ExitCode::from(UNABLE),
            Err(reason) => {
                eprintln!("slug4rust: {reason}");
                ExitCode::from(UNABLE)
            }
        }
    }

    // Whether every run was counted, once the report is written.
    fn reported(&self) -> Result<bool, String> {
        let path = self.environment.variable(REPORT).ok_or_else(|| {
            format!("{REPORT} is not set: it names the file the report is written to")
        })?;
        let maps: Vec<ScopeMap> = self
            .selected()?
            .iter()
            .map(|profile| ProfileRunner::run(profile))
            .collect();
        self.sink
            .write(&path, &ScopeMapJson::write(&maps))
            .map_err(|failure| failure.to_string())?;
        Ok(maps.iter().all(|map| map.failure.is_none()))
    }

    fn selected(&self) -> Result<Vec<&'static Profile>, String> {
        let Some(name) = self.environment.variable(PROFILE) else {
            return Ok(self.profiles.iter().collect());
        };
        let chosen: Vec<&'static Profile> = self
            .profiles
            .iter()
            .filter(|profile| profile.name == name)
            .collect();
        if chosen.is_empty() {
            Err(format!(
                "{PROFILE} names {name}, which no profile is called"
            ))
        } else {
            Ok(chosen)
        }
    }
}
