// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::hint::black_box;
use std::process::ExitCode;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use slug4rust::run::profile::Profile;
use slug4rust::run::run::Run;
use slug4rust_host::file_report_sink::FileReportSink;
use slug4rust_host::process_environment::ProcessEnvironment;
use slug4rust_host::profile_main::ProfileMain;

static PROFILES: [Profile; 2] = [
    Profile {
        name: "reopened",
        seed: 2026,
        body: reopened,
    },
    Profile {
        name: "wandering",
        seed: 2026,
        body: wandering,
    },
];

fn reopened(run: &Run) {
    run.scope("outer", || run.scope("outer", || black_box(10_u64)));
}

// A loop as long as the clock's nanoseconds say: a different count on every
// run, as a profile seeded from the time would have.
fn wandering(run: &Run) {
    let rounds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.subsec_nanos() % 1_000_000);
    run.scope("work", || {
        (0..rounds).fold(0_u32, |sum, round| sum.wrapping_add(black_box(round)))
    });
}

fn main() -> ExitCode {
    ProfileMain::new(&PROFILES, &ProcessEnvironment, &FileReportSink).run()
}
