// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;

use crate::report::json_writer::JsonWriter;
use crate::report::mapped_scope::MappedScope;
use crate::report::scope_map::ScopeMap;

// The report a profile target writes: every profile it ran, with its scopes by
// slot. Keys in a fixed order, so two runs of one profile write one text.
pub struct ScopeMapJson;

impl ScopeMapJson {
    const VERSION: u64 = 1;

    #[must_use]
    pub fn write(maps: &[ScopeMap]) -> String {
        let writer = JsonWriter::new()
            .begin_object()
            .key("version")
            .number(Self::VERSION)
            .key("profiles")
            .begin_array();
        let mut text = maps
            .iter()
            .fold(writer, Self::profile)
            .end_array()
            .end_object()
            .into_text();
        text.push('\n');
        text
    }

    fn profile(writer: JsonWriter, map: &ScopeMap) -> JsonWriter {
        let writer = writer
            .begin_object()
            .key("profile")
            .string(&map.profile)
            .key("seed")
            .number(map.seed)
            .key("failure");
        let writer = match &map.failure {
            Some(failure) => writer.string(failure),
            None => writer.null(),
        };
        map.scopes
            .iter()
            .enumerate()
            .fold(writer.key("scopes").begin_array(), Self::scope)
            .end_array()
            .end_object()
    }

    fn scope(writer: JsonWriter, (slot, scope): (usize, &MappedScope)) -> JsonWriter {
        let writer = writer
            .begin_object()
            .key("slot")
            .number(slot as u64)
            .key("name")
            .string(&scope.name)
            .key("number");
        let writer = match scope.number {
            Some(number) => writer.number(u64::from(number)),
            None => writer.null(),
        }
        .key("parent");
        match scope.parent {
            Some(parent) => writer.number(parent as u64),
            None => writer.null(),
        }
        .end_object()
    }
}
