// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use serde::Serialize;

// The triple and CPU class a check or a report holds, as their JSON writes
// them.
#[derive(Serialize)]
pub struct TargetRecord<'a> {
    pub triple: &'a str,
    pub cpu_class: &'a str,
}
