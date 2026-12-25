// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::collections::BTreeMap;

use serde::Deserialize;
use serde::Serialize;
use serde_json::from_str;
use serde_json::to_string_pretty;
use slug4rust::budget::budget::Budget;
use slug4rust::budget::conditions::Conditions;
use slug4rust::budget::measuring_target::MeasuringTarget;
use slug4rust::budget::profile_budget::ProfileBudget;
use slug4rust::budget::tolerance::Tolerance;

use crate::system::ports::unable::Unable;

const KIND: &str = "budget";
const VERSION: u64 = 1;

type Profiles = BTreeMap<String, BudgetProfileRecord>;

#[derive(Serialize, Deserialize)]
struct BudgetDocument {
    pub slug4rust: String,
    pub version: u64,
    pub targets: BTreeMap<String, BTreeMap<String, Profiles>>,
}

#[derive(Serialize, Deserialize)]
struct BudgetProfileRecord {
    pub toolchain: String,
    pub valgrind: String,
    pub figures: BTreeMap<String, u64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tolerances: BTreeMap<String, BudgetToleranceRecord>,
}

#[derive(Serialize, Deserialize)]
struct BudgetToleranceRecord {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub absolute: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relative: Option<f64>,
}

// The budget file: by triple, then CPU class, then profile, each profile with
// the toolchain and Valgrind it was recorded under. Read into the core's
// budget, refusing a document of another kind or version; written with every
// key sorted and two spaces a level, so the same budget is the same bytes and
// a change reads as a diff.
pub struct BudgetFile;

impl BudgetFile {
    pub fn read(path: &str, text: &str) -> Result<Budget, Unable> {
        let unreadable = |reason: String| Unable::UnreadableBudget {
            path: String::from(path),
            reason,
        };
        let document: BudgetDocument =
            from_str(text).map_err(|error| unreadable(error.to_string()))?;
        if document.slug4rust != KIND {
            return Err(unreadable(format!(
                "it is a {}, not a budget",
                document.slug4rust
            )));
        }
        if document.version != VERSION {
            return Err(unreadable(format!(
                "it is version {}; this slug4rust reads version {VERSION}",
                document.version
            )));
        }
        let targets = document
            .targets
            .into_iter()
            .flat_map(|(triple, classes)| {
                classes.into_iter().map(move |(cpu_class, profiles)| {
                    let target = MeasuringTarget {
                        triple: triple.clone(),
                        cpu_class,
                    };
                    let profiles = profiles
                        .into_iter()
                        .map(|(name, profile)| (name, Self::profile(profile)))
                        .collect();
                    (target, profiles)
                })
            })
            .collect();
        Ok(Budget { targets })
    }

    #[must_use]
    pub fn write(budget: &Budget) -> String {
        let mut targets: BTreeMap<String, BTreeMap<String, Profiles>> = BTreeMap::new();
        for (target, profiles) in &budget.targets {
            let profiles = profiles
                .iter()
                .map(|(name, profile)| (name.clone(), Self::record(profile)))
                .collect();
            targets
                .entry(target.triple.clone())
                .or_default()
                .insert(target.cpu_class.clone(), profiles);
        }
        let document = BudgetDocument {
            slug4rust: String::from(KIND),
            version: VERSION,
            targets,
        };
        let mut text = to_string_pretty(&document).expect("a budget always writes as JSON");
        text.push('\n');
        text
    }

    fn profile(record: BudgetProfileRecord) -> ProfileBudget {
        ProfileBudget {
            figures: record.figures,
            tolerances: record
                .tolerances
                .into_iter()
                .map(|(path, tolerance)| {
                    (path, Tolerance::new(tolerance.absolute, tolerance.relative))
                })
                .collect(),
            conditions: Conditions {
                toolchain: record.toolchain,
                valgrind: record.valgrind,
            },
        }
    }

    fn record(profile: &ProfileBudget) -> BudgetProfileRecord {
        BudgetProfileRecord {
            toolchain: profile.conditions.toolchain.clone(),
            valgrind: profile.conditions.valgrind.clone(),
            figures: profile.figures.clone(),
            tolerances: profile
                .tolerances
                .iter()
                .map(|(path, tolerance)| {
                    (
                        path.clone(),
                        BudgetToleranceRecord {
                            absolute: tolerance.absolute(),
                            relative: tolerance.relative(),
                        },
                    )
                })
                .collect(),
        }
    }
}
