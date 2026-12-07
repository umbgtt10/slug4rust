// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use serde::Serialize;
use serde_json::to_string;
use slug4rust::budget::check_outcome::CheckOutcome;
use slug4rust::budget::verdict::Verdict;

use crate::formats::target_record::TargetRecord;
use crate::formats::verdict_name::VerdictName;

const VERSION: u64 = 1;

#[derive(Serialize)]
struct CheckDocument<'a> {
    pub slug4rust: &'static str,
    pub version: u64,
    pub target: TargetRecord<'a>,
    pub verdict: &'static str,
    pub profiles: Vec<CheckProfileRecord<'a>>,
}

#[derive(Serialize)]
struct CheckProfileRecord<'a> {
    pub name: &'a str,
    pub figures: Vec<CheckFigureRecord<'a>>,
}

#[derive(Serialize)]
struct CheckFigureRecord<'a> {
    pub path: &'a str,
    pub budget: Option<u64>,
    pub measured: Option<u64>,
    pub allowed: Option<u64>,
    pub verdict: &'static str,
}

// A check as one line of JSON, as the family's tools write theirs: the triple
// and CPU class, the verdict of the whole -- the toolchain moved if any figure
// says so, else over if any figure fails -- and every figure's budget,
// measurement, allowance and verdict.
pub struct CheckJson;

impl CheckJson {
    #[must_use]
    pub fn write(outcome: &CheckOutcome) -> String {
        let document = CheckDocument {
            slug4rust: "check",
            version: VERSION,
            target: TargetRecord {
                triple: &outcome.target.triple,
                cpu_class: &outcome.target.cpu_class,
            },
            verdict: Self::verdict(outcome),
            profiles: outcome
                .profiles
                .iter()
                .map(|profile| CheckProfileRecord {
                    name: &profile.name,
                    figures: profile
                        .figures
                        .iter()
                        .map(|figure| CheckFigureRecord {
                            path: &figure.path,
                            budget: figure.budget,
                            measured: figure.measured,
                            allowed: figure.allowed,
                            verdict: VerdictName::of(figure.verdict),
                        })
                        .collect(),
                })
                .collect(),
        };
        let mut text = to_string(&document).expect("a check always writes as JSON");
        text.push('\n');
        text
    }

    fn verdict(outcome: &CheckOutcome) -> &'static str {
        let verdicts: Vec<Verdict> = outcome
            .profiles
            .iter()
            .flat_map(|profile| &profile.figures)
            .map(|figure| figure.verdict)
            .collect();
        if verdicts.contains(&Verdict::ToolchainMoved) {
            VerdictName::of(Verdict::ToolchainMoved)
        } else if verdicts.iter().any(|verdict| verdict.fails()) {
            VerdictName::of(Verdict::Over)
        } else {
            VerdictName::of(Verdict::Within)
        }
    }
}
