// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use serde::Deserialize;
use serde_json::from_str;
use slug4rust::report::mapped_scope::MappedScope;
use slug4rust::report::scope_map::ScopeMap;

use crate::system::ports::unable::Unable;

const VERSION: u64 = 1;

#[derive(Deserialize)]
struct MapDocument {
    pub version: u64,
    pub profiles: Vec<MapProfileRecord>,
}

#[derive(Deserialize)]
struct MapProfileRecord {
    pub profile: String,
    pub seed: u64,
    pub failure: Option<String>,
    pub scopes: Vec<MapScopeRecord>,
}

#[derive(Deserialize)]
struct MapScopeRecord {
    pub slot: usize,
    pub name: String,
    pub number: Option<u32>,
    pub parent: Option<usize>,
}

// The scope maps a profile target writes, read back: each profile's failure,
// if any, and its scopes in slot order. A document of another version, or a
// scope out of its slot's place, is refused.
pub struct ScopeMapFile;

impl ScopeMapFile {
    pub fn read(text: &str) -> Result<Vec<ScopeMap>, Unable> {
        let document: MapDocument =
            from_str(text).map_err(|error| Unable::UnreadableReport(error.to_string()))?;
        if document.version != VERSION {
            return Err(Unable::UnreadableReport(format!(
                "it is version {}; this slug4rust reads version {VERSION}",
                document.version
            )));
        }
        document.profiles.into_iter().map(Self::map).collect()
    }

    fn map(record: MapProfileRecord) -> Result<ScopeMap, Unable> {
        let scopes = record
            .scopes
            .into_iter()
            .enumerate()
            .map(|(slot, scope)| {
                if scope.slot == slot {
                    Ok(MappedScope {
                        name: scope.name,
                        number: scope.number,
                        parent: scope.parent,
                    })
                } else {
                    Err(Unable::UnreadableReport(format!(
                        "profile {} lists slot {} where slot {slot} belongs",
                        record.profile, scope.slot
                    )))
                }
            })
            .collect::<Result<Vec<MappedScope>, Unable>>()?;
        Ok(ScopeMap {
            profile: record.profile,
            seed: record.seed,
            failure: record.failure,
            scopes,
        })
    }
}
