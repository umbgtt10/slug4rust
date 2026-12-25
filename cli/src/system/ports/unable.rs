// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::fmt;

// Why the figures could not be measured, or a budget could not be read or
// written -- every one of them exit code 2, never a verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unable {
    NoProfileTarget,
    SeveralProfileTargets(Vec<String>),
    NotAProfileTarget(String),
    NoValgrind(String),
    NoProfileExecutable(String),
    NoStaticTarget(String),
    NoWorkDirectory {
        path: String,
        reason: String,
    },
    NotCopied {
        path: String,
        reason: String,
    },
    NotWritten(String),
    NoCpuClass(String),
    UnreadableCosts {
        profile: String,
        reason: String,
    },
    NotJoined {
        profile: String,
        reason: String,
    },
    Nondeterministic {
        profile: String,
        figures: Vec<String>,
    },
    Launch {
        program: String,
        reason: String,
    },
    Failed {
        command: String,
        code: Option<i32>,
    },
    UnreadableMetadata(String),
    NoHostTriple,
    NotMeasured {
        profile: String,
        status: String,
    },
    UnreadableReport(String),
    UnreadableBudget {
        path: String,
        reason: String,
    },
    UnwritableBudget {
        path: String,
        reason: String,
    },
}

impl fmt::Display for Unable {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoProfileTarget => write!(
                formatter,
                "no package of the workspace has a test target named slug"
            ),
            Self::SeveralProfileTargets(packages) => write!(
                formatter,
                "several packages have a test target named slug -- name one with --package: {}",
                packages.join(", ")
            ),
            Self::NotAProfileTarget(package) => {
                write!(formatter, "package {package} has no test target named slug")
            }
            Self::NoValgrind(reason) => write!(
                formatter,
                "Valgrind counts the instructions and could not be run: {reason} -- install it, on Debian or Ubuntu with sudo apt install valgrind"
            ),
            Self::NoProfileExecutable(package) => write!(
                formatter,
                "cargo built no executable for the slug test target of package {package}"
            ),
            Self::NoStaticTarget(host) => write!(
                formatter,
                "the profiles are counted as a static musl build, and host {host} has no linux-musl twin to build one for"
            ),
            Self::NoWorkDirectory { path, reason } => write!(
                formatter,
                "the work directory {path} could not be made: {reason}"
            ),
            Self::NotCopied { path, reason } => write!(
                formatter,
                "the profile target could not be copied to {path}: {reason}"
            ),
            Self::NotWritten(path) => write!(formatter, "the run wrote no {path}"),
            Self::NoCpuClass(profile) => write!(
                formatter,
                "Valgrind's log for profile {profile} names no CPU class: it has no `Arch and hwcaps` line"
            ),
            Self::UnreadableCosts { profile, reason } => write!(
                formatter,
                "Callgrind's output for profile {profile} could not be read: {reason}"
            ),
            Self::NotJoined { profile, reason } => write!(
                formatter,
                "profile {profile}'s figures could not be made: {reason}"
            ),
            Self::Nondeterministic { profile, figures } => write!(
                formatter,
                "profile {profile} counted differently on two runs, in {}: it is not deterministic",
                figures.join(", ")
            ),
            Self::Launch { program, reason } => {
                write!(formatter, "could not start {program}: {reason}")
            }
            Self::Failed {
                command,
                code: Some(code),
            } => write!(formatter, "{command} failed with exit code {code}"),
            Self::Failed {
                command,
                code: None,
            } => write!(formatter, "{command} was ended by a signal"),
            Self::UnreadableMetadata(reason) => {
                write!(formatter, "cargo metadata could not be read: {reason}")
            }
            Self::NoHostTriple => write!(formatter, "rustc -vV named no host"),
            Self::NotMeasured { profile, status } => write!(
                formatter,
                "profile {profile} could not be measured: {status}"
            ),
            Self::UnreadableReport(reason) => {
                write!(formatter, "the report could not be read: {reason}")
            }
            Self::UnreadableBudget { path, reason } => {
                write!(formatter, "the budget {path} could not be read: {reason}")
            }
            Self::UnwritableBudget { path, reason } => write!(
                formatter,
                "the budget {path} could not be written: {reason}"
            ),
        }
    }
}
