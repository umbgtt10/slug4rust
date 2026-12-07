// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

#[cfg(not(configured))]
compile_error!("built without the project's own rustflags");

use std::hint::black_box;
use std::process::ExitCode;

use slug4rust::run::profile::Profile;
use slug4rust::run::run::Run;
use slug4rust_host::file_report_sink::FileReportSink;
use slug4rust_host::process_environment::ProcessEnvironment;
use slug4rust_host::profile_main::ProfileMain;

static PROFILES: [Profile; 1] = [Profile {
    name: "configured",
    seed: 2026,
    body: configured,
}];

fn configured(run: &Run) {
    black_box(run.scope("work", || black_box(7_u64)));
}

fn main() -> ExitCode {
    ProfileMain::new(&PROFILES, &ProcessEnvironment, &FileReportSink).run()
}
