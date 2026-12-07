// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::to_string;

use crate::formats::target_record::TargetRecord;
use crate::profiles::measurement::Measurement;

const VERSION: u64 = 1;

#[derive(Serialize)]
struct ReportDocument<'a> {
    pub slug4rust: &'static str,
    pub version: u64,
    pub target: TargetRecord<'a>,
    pub toolchain: &'a str,
    pub valgrind: &'a str,
    pub profiles: Vec<ReportProfileRecord<'a>>,
}

#[derive(Serialize)]
struct ReportProfileRecord<'a> {
    pub name: &'a str,
    pub figures: BTreeMap<&'a str, u64>,
}

// A measurement as one line of JSON: the triple and CPU class, the toolchain
// and Valgrind, and each profile's figures by path.
pub struct ReportJson;

impl ReportJson {
    #[must_use]
    pub fn write(measurement: &Measurement) -> String {
        let document = ReportDocument {
            slug4rust: "report",
            version: VERSION,
            target: TargetRecord {
                triple: &measurement.target.triple,
                cpu_class: &measurement.target.cpu_class,
            },
            toolchain: &measurement.conditions.toolchain,
            valgrind: &measurement.conditions.valgrind,
            profiles: measurement
                .profiles
                .iter()
                .map(|profile| ReportProfileRecord {
                    name: &profile.name,
                    figures: profile
                        .figures
                        .iter()
                        .map(|figure| (figure.path.as_str(), figure.value))
                        .collect(),
                })
                .collect(),
        };
        let mut text = to_string(&document).expect("a report always writes as JSON");
        text.push('\n');
        text
    }
}
