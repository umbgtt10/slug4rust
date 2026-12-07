// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// The machine a gate runs on, as the own budget asks it: its operating
// system.
pub trait Machine {
    fn operating_system(&self) -> String;
}
