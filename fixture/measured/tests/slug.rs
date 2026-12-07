// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::hint::black_box;
use std::process::ExitCode;

use measured::work::Work;
use slug4rust::run::profile::Profile;
use slug4rust::run::run::Run;
use slug4rust_host::file_report_sink::FileReportSink;
use slug4rust_host::process_environment::ProcessEnvironment;
use slug4rust_host::profile_main::ProfileMain;

static PROFILES: [Profile; 5] = [
    Profile {
        name: "copied",
        seed: 2026,
        body: copied,
    },
    Profile {
        name: "empty",
        seed: 2026,
        body: empty,
    },
    Profile {
        name: "loop",
        seed: 2026,
        body: looped,
    },
    Profile {
        name: "nested",
        seed: 2026,
        body: nested,
    },
    Profile {
        name: "numbered",
        seed: 2026,
        body: numbered,
    },
];

fn copied(run: &Run) {
    black_box(run.scope("copy", || {
        (300..1_300)
            .step_by(37)
            .map(|bytes| Work::copied(black_box(bytes)))
            .fold(0_u8, u8::wrapping_add)
    }));
}

fn empty(_run: &Run) {}

fn looped(run: &Run) {
    black_box(run.scope("work", || Work::summed(1_000)));
}

fn nested(run: &Run) {
    run.scope("outer", || {
        black_box(Work::summed(1_000));
        black_box(run.scope("inner", || Work::summed(500)));
    });
}

fn numbered(run: &Run) {
    for number in 1..=3 {
        black_box(run.scope_numbered("node", number, || {
            Work::summed(u64::from(number) * 100)
        }));
    }
}

fn main() -> ExitCode {
    ProfileMain::new(&PROFILES, &ProcessEnvironment, &FileReportSink).run()
}
