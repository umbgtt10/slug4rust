// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// The trampolines' symbols as Callgrind writes them, mangled in Rust's v0
// scheme: slug4rust's `Trampolines`, the profile's by its name and a scope's
// by its name and the slot its const parameter carries, in hexadecimal --
// `16scope_trampolineKj1f_` is slot 31. Callgrind marks a function called
// inside itself with a `'` and a level; LLVM renames a symbol it promotes out
// of its unit with a `.llvm.` suffix, and a v0 symbol never holds a `.`.
pub struct TrampolineSymbol;

impl TrampolineSymbol {
    const CRATE: &'static str = "9slug4rust";
    const OWNER: &'static str = "11Trampolines";
    const PROFILE: &'static str = "18profile_trampoline";
    const SCOPE: &'static str = "16scope_trampolineKj";

    #[must_use]
    pub fn is_profile(name: &str) -> bool {
        let symbol = name.split_once('.').map_or(name, |(symbol, _)| symbol);
        Self::is_ours(symbol) && symbol.ends_with(Self::PROFILE)
    }

    #[must_use]
    pub fn is_recursion(name: &str) -> bool {
        name.rsplit_once('\'').is_some_and(|(_, level)| {
            !level.is_empty() && level.chars().all(|digit| digit.is_ascii_digit())
        })
    }

    #[must_use]
    pub fn scope_slot(name: &str) -> Option<usize> {
        if !Self::is_ours(name) {
            return None;
        }
        let (_, rest) = name.split_once(Self::SCOPE)?;
        let (hex, _) = rest.split_once('_')?;
        usize::from_str_radix(hex, 16).ok()
    }

    fn is_ours(name: &str) -> bool {
        name.contains(Self::CRATE) && name.contains(Self::OWNER)
    }
}
