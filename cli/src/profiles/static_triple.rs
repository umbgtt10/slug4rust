// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::system::ports::unable::Unable;

const GNU: &str = "-linux-gnu";
const MUSL: &str = "-linux-musl";

// The triple a profile target is built for: the host's linux-musl twin, so
// the binary is static and carries its own libc -- the Rust toolchain's, not
// the host's, whose `malloc` and `memcpy` differ from one glibc to the next
// and would move a figure with nothing of the project's changed.
pub struct StaticTriple;

impl StaticTriple {
    pub fn of(host: &str) -> Result<String, Unable> {
        if host.ends_with(MUSL) {
            return Ok(String::from(host));
        }
        host.strip_suffix(GNU)
            .map(|architecture| format!("{architecture}{MUSL}"))
            .ok_or_else(|| Unable::NoStaticTarget(String::from(host)))
    }
}
