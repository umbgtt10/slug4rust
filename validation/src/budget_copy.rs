// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::fs::read_to_string;
use std::fs::write;
use std::path::PathBuf;
use std::sync::OnceLock;

use serde_json::Map;
use serde_json::Value;
use serde_json::from_str;
use serde_json::to_string_pretty;
use tempfile::TempDir;

use crate::subcommand_run::SubcommandRun;

const BUDGET: &str = "slug4rust-budget.json";

static RECORDED: OnceLock<String> = OnceLock::new();

type Profiles = Map<String, Value>;

// A budget file of a scenario's own, in a scratch directory: absent, or the
// fixture's budget as `record` writes it on this machine -- recorded once a
// test run -- and then edited under every triple and CPU class: a figure set
// or removed, a profile removed or copied under another name, the toolchain
// changed, or the whole file made unreadable.
pub struct BudgetCopy {
    directory: TempDir,
}

impl BudgetCopy {
    #[must_use]
    pub fn absent() -> Self {
        Self {
            directory: TempDir::new().expect("a scratch directory"),
        }
    }

    #[must_use]
    pub fn recorded() -> Self {
        let text = RECORDED.get_or_init(|| {
            let scratch = Self::absent();
            let run = SubcommandRun::in_fixture(&["record", "--budget", &scratch.path()]);
            assert_eq!(run.exit_code(), Some(0), "{}", run.stderr());
            read_to_string(scratch.file()).expect("record writes the budget")
        });
        let budget = Self::absent();
        write(budget.file(), text).expect("the copy is writable");
        budget
    }

    #[must_use]
    pub fn corrupted(self) -> Self {
        write(self.file(), "not json").expect("the copy is writable");
        self
    }

    // A figure of one profile, under the first triple and class.
    #[must_use]
    pub fn figure(&self, profile: &str, path: &str) -> Option<u64> {
        let budget: Value = from_str(&read_to_string(self.file()).ok()?).ok()?;
        budget["targets"]
            .as_object()?
            .values()
            .filter_map(Value::as_object)
            .flat_map(Map::values)
            .find_map(|profiles| profiles[profile]["figures"][path].as_u64())
    }

    #[must_use]
    pub fn path(&self) -> String {
        self.file().to_string_lossy().into_owned()
    }

    #[must_use]
    pub fn with_figure(self, profile: &str, path: &str, value: Option<u64>) -> Self {
        self.edited(|mut profiles| {
            let figures = profiles[profile]["figures"]
                .as_object_mut()
                .expect("the profile is budgeted");
            match value {
                Some(value) => figures.insert(String::from(path), Value::from(value)),
                None => figures.remove(path),
            };
            profiles
        })
    }

    #[must_use]
    pub fn with_profile_copied(self, profile: &str, name: &str) -> Self {
        self.edited(|mut profiles| {
            let copied = profiles[profile].clone();
            profiles.insert(String::from(name), copied);
            profiles
        })
    }

    #[must_use]
    pub fn with_toolchain(self, toolchain: &str) -> Self {
        self.edited(|mut profiles| {
            for profile in profiles.values_mut() {
                profile["toolchain"] = Value::from(toolchain);
            }
            profiles
        })
    }

    #[must_use]
    pub fn without_profile(self, profile: &str) -> Self {
        self.edited(|mut profiles| {
            profiles.remove(profile);
            profiles
        })
    }

    // The copy with every class's profiles passed through `edit`.
    fn edited(self, edit: impl Fn(Profiles) -> Profiles) -> Self {
        let text = read_to_string(self.file()).expect("the copy");
        let mut budget: Value = from_str(&text).expect("the copy is JSON");
        for classes in budget["targets"]
            .as_object_mut()
            .expect("the budget has targets")
            .values_mut()
        {
            for profiles in classes
                .as_object_mut()
                .expect("a triple holds classes")
                .values_mut()
            {
                let held = profiles.as_object().cloned().unwrap_or_default();
                *profiles = Value::Object(edit(held));
            }
        }
        write(self.file(), to_string_pretty(&budget).expect("JSON")).expect("the copy is writable");
        self
    }

    fn file(&self) -> PathBuf {
        self.directory.path().join(BUDGET)
    }
}
