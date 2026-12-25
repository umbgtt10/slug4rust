// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use slug4rust::callgrind::callgrind_costs::CallgrindCosts;
use slug4rust::callgrind::figure_join::FigureJoin;
use slug4rust::figures::figure::Figure;

use crate::profiles::counted_profile::CountedProfile;
use crate::profiles::scope_map_file::ScopeMapFile;
use crate::profiles::work_paths::WorkPaths;
use crate::system::ports::command_runner::CommandRunner;
use crate::system::ports::file_store::FileStore;
use crate::system::ports::invocation::Invocation;
use crate::system::ports::store_failure::StoreFailure;
use crate::system::ports::unable::Unable;

const EXECUTABLE: &str = "./slug";
const HWCAPS: &str = "Arch and hwcaps: ";
const PROFILE: &str = "SLUG4RUST_PROFILE";
const REPORT: &str = "SLUG4RUST_REPORT";

// One profile counted: run alone under Callgrind, its symbols left mangled so
// each trampoline's slot can be read, Valgrind's verbose log written to a file
// of its own so the profile's own errors still show; then the CPU class read
// from the log, and the scope map and Callgrind's costs joined into figures.
// What an earlier run left is removed first.
//
// The program starts from the same stack on every machine and in every shell:
// its arguments, its environment and its path sit on that stack, and their
// length moves its alignment, and with it what alignment-dependent code such as
// `memcpy` executes. So it runs as `./slug`, the profile target's copy, in the
// work directory, with an environment of its two variables alone, the report's
// a name relative to it.
pub struct ProfileCounter<'a> {
    runner: &'a dyn CommandRunner,
    files: &'a dyn FileStore,
}

impl<'a> ProfileCounter<'a> {
    #[must_use]
    pub fn new(runner: &'a dyn CommandRunner, files: &'a dyn FileStore) -> Self {
        Self { runner, files }
    }

    pub fn count(&self, paths: &WorkPaths, profile: &str) -> Result<CountedProfile, Unable> {
        let (map, costs, log) = (
            paths.scope_map(profile),
            paths.costs(profile),
            paths.log(profile),
        );
        for path in [&map, &costs, &log] {
            self.files.remove(path).map_err(Self::unreadable)?;
        }
        let code = self.runner.run(&Self::invocation(paths, profile))?.code;
        if code != Some(0) {
            return Err(Unable::Failed {
                command: format!("valgrind --tool=callgrind {EXECUTABLE} (profile {profile})"),
                code,
            });
        }
        let cpu_class = Self::cpu_class(&self.written(&log)?)
            .ok_or_else(|| Unable::NoCpuClass(String::from(profile)))?;
        let scope_map = ScopeMapFile::read(&self.written(&map)?)?
            .into_iter()
            .find(|scope_map| scope_map.profile == profile)
            .ok_or_else(|| Unable::UnreadableReport(format!("{map} maps no profile {profile}")))?;
        let costs = CallgrindCosts::parse(&self.written(&costs)?).map_err(|failure| {
            Unable::UnreadableCosts {
                profile: String::from(profile),
                reason: failure.to_string(),
            }
        })?;
        let figures =
            FigureJoin::figures(&scope_map, &costs).map_err(|failure| Unable::NotJoined {
                profile: String::from(profile),
                reason: failure.to_string(),
            })?;
        Ok(CountedProfile {
            name: String::from(profile),
            cpu_class,
            figures: figures
                .into_iter()
                .map(|(path, value)| Figure { path, value })
                .collect(),
        })
    }

    // The class Valgrind presented the program, the last of the capabilities
    // its verbose log's `Arch and hwcaps` line names.
    fn cpu_class(log: &str) -> Option<String> {
        log.lines()
            .find_map(|line| line.split_once(HWCAPS))
            .and_then(|(_, hwcaps)| hwcaps.rsplit(", ").next())
            .map(|class| String::from(class.trim()))
    }

    fn invocation(paths: &WorkPaths, profile: &str) -> Invocation {
        Invocation {
            program: String::from("valgrind"),
            arguments: vec![
                String::from("-v"),
                format!("--log-file={}", paths.log(profile)),
                String::from("--tool=callgrind"),
                String::from("--demangle=no"),
                String::from("--dump-instr=no"),
                String::from("--compress-strings=no"),
                String::from("--compress-pos=no"),
                format!("--callgrind-out-file={}", paths.costs(profile)),
                String::from(EXECUTABLE),
            ],
            directory: Some(paths.directory()),
            environment: vec![
                (String::from(PROFILE), String::from(profile)),
                (String::from(REPORT), paths.report_name(profile)),
            ],
            shows_errors: true,
            clears_environment: true,
        }
    }

    fn unreadable(failure: StoreFailure) -> Unable {
        let StoreFailure { path, reason } = failure;
        Unable::UnreadableReport(format!("{path}: {reason}"))
    }

    fn written(&self, path: &str) -> Result<String, Unable> {
        self.files
            .read(path)
            .map_err(Self::unreadable)?
            .ok_or_else(|| Unable::NotWritten(String::from(path)))
    }
}
