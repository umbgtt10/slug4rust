// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::collections::BTreeSet;

use slug4rust::budget::budget::Budget;
use slug4rust::budget::conditions::Conditions;
use slug4rust::budget::measured_profile::MeasuredProfile;
use slug4rust::budget::measuring_target::MeasuringTarget;

use crate::profiles::counted_profile::CountedProfile;
use crate::profiles::measurement::Measurement;
use crate::profiles::profile_builder::ProfileBuilder;
use crate::profiles::profile_counter::ProfileCounter;
use crate::profiles::profile_lister::ProfileLister;
use crate::profiles::profile_target::ProfileTarget;
use crate::profiles::static_triple::StaticTriple;
use crate::profiles::toolchain_reader::ToolchainReader;
use crate::profiles::valgrind_version::ValgrindVersion;
use crate::profiles::work_paths::WorkPaths;
use crate::system::ports::command_runner::CommandRunner;
use crate::system::ports::file_store::FileStore;
use crate::system::ports::unable::Unable;

// A profile target measured, as the design orders it: Valgrind asked for
// first, the toolchain read, the target built, its profiles listed by a native
// run and each counted under Callgrind. Given the budget, a profile it does not
// hold yet is counted twice and must agree -- nondeterminism caught before a
// budget exists to be flaky; without one, as a report is, each once.
pub struct ProfileMeasurer<'a> {
    runner: &'a dyn CommandRunner,
    files: &'a dyn FileStore,
}

impl<'a> ProfileMeasurer<'a> {
    #[must_use]
    pub fn new(runner: &'a dyn CommandRunner, files: &'a dyn FileStore) -> Self {
        Self { runner, files }
    }

    pub fn measure(
        &self,
        target: &ProfileTarget,
        profile: Option<&str>,
        budget: Option<&Budget>,
    ) -> Result<Measurement, Unable> {
        let valgrind = ValgrindVersion::new(self.runner).read()?;
        let toolchain = ToolchainReader::new(self.runner).read(&target.workspace_root)?;
        let paths = WorkPaths::new(target);
        self.files
            .create_directory(&paths.directory())
            .map_err(|failure| Unable::NoWorkDirectory {
                path: failure.path,
                reason: failure.reason,
            })?;
        let triple = StaticTriple::of(&toolchain.triple)?;
        let executable = ProfileBuilder::new(self.runner).build(target, &paths, &triple)?;
        self.files
            .copy(&executable, &paths.executable())
            .map_err(|failure| Unable::NotCopied {
                path: paths.executable(),
                reason: failure.reason,
            })?;
        let names =
            ProfileLister::new(self.runner, self.files).list(&paths, &executable, profile)?;
        let callgrind = ProfileCounter::new(self.runner, self.files);
        let counted = names
            .iter()
            .map(|name| callgrind.count(&paths, name))
            .collect::<Result<Vec<CountedProfile>, Unable>>()?;
        let measuring = MeasuringTarget {
            triple,
            cpu_class: counted
                .first()
                .map(|first| first.cpu_class.clone())
                .unwrap_or_default(),
        };
        for first in counted
            .iter()
            .filter(|first| budget.is_some_and(|budget| Self::is_new(budget, &measuring, first)))
        {
            Self::agreed(first, &callgrind.count(&paths, &first.name)?)?;
        }
        let conditions = Conditions {
            toolchain: toolchain.version,
            valgrind,
        };
        Ok(Measurement {
            target: measuring,
            profiles: counted
                .into_iter()
                .map(|counted| MeasuredProfile {
                    name: counted.name,
                    figures: counted.figures,
                    conditions: conditions.clone(),
                })
                .collect(),
            conditions,
        })
    }

    // Two counts of one profile that agree, or the figures they differ in.
    fn agreed(first: &CountedProfile, second: &CountedProfile) -> Result<(), Unable> {
        let differing: BTreeSet<&str> = first
            .figures
            .iter()
            .chain(&second.figures)
            .filter(|figure| !(first.figures.contains(figure) && second.figures.contains(figure)))
            .map(|figure| figure.path.as_str())
            .collect();
        if differing.is_empty() {
            Ok(())
        } else {
            Err(Unable::Nondeterministic {
                profile: first.name.clone(),
                figures: differing.into_iter().map(String::from).collect(),
            })
        }
    }

    fn is_new(budget: &Budget, target: &MeasuringTarget, counted: &CountedProfile) -> bool {
        budget
            .targets
            .get(target)
            .is_none_or(|profiles| !profiles.contains_key(&counted.name))
    }
}
