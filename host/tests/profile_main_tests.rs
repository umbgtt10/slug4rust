// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::fake_environment::FakeEnvironment;
use crate::support::fake_report_sink::FakeReportSink;
use slug4rust::profiles::profile::Profile;
use slug4rust::run::run::Run;
use slug4rust_host::profile_main::ProfileMain;
use std::process::ExitCode;

static PROFILES: [Profile; 2] = [
    Profile {
        name: "scoped",
        seed: 2026,
        body: scoped,
    },
    Profile {
        name: "reopened",
        seed: 7,
        body: reopened,
    },
];
const REPORT: &str = "/reports/measured.json";

fn leaked<T>(value: T) -> &'static T {
    Box::leak(Box::new(value))
}

fn profile_main(environment: FakeEnvironment, sink: &'static FakeReportSink) -> ProfileMain {
    ProfileMain::new(&PROFILES, leaked(environment), sink)
}

fn reopened(run: &Run) {
    run.scope("outer", || run.scope("outer", || ()));
}

fn scoped(run: &Run) {
    run.scope_numbered("node", 1, || ());
}

#[test]
fn run_of_a_profile_that_fails_exits_2_and_still_writes() {
    // Arrange
    let sink = leaked(FakeReportSink::new());
    let main = profile_main(
        FakeEnvironment::new()
            .with("SLUG4RUST_REPORT", REPORT)
            .with("SLUG4RUST_PROFILE", "reopened"),
        sink,
    );

    // Act
    let code = main.run();

    // Assert
    assert_eq!(code, ExitCode::from(2));
    let written = sink.written();
    assert_eq!(written.len(), 1);
    assert!(
        written[0]
            .1
            .contains("\"failure\": \"scope `outer` is opened inside itself")
    );
}

#[test]
fn run_of_every_profile_writes_each_to_the_path_named() {
    // Arrange
    let sink = leaked(FakeReportSink::new());
    let main = profile_main(
        FakeEnvironment::new().with("SLUG4RUST_REPORT", REPORT),
        sink,
    );

    // Act
    let code = main.run();

    // Assert
    assert_eq!(code, ExitCode::from(2));
    let written = sink.written();
    assert_eq!(written.len(), 1);
    assert_eq!(written[0].0, REPORT);
    assert!(written[0].1.contains("\"profile\": \"scoped\""));
    assert!(written[0].1.contains("\"profile\": \"reopened\""));
}

#[test]
fn run_whose_report_cannot_be_written_exits_2() {
    // Arrange
    let main = profile_main(
        FakeEnvironment::new()
            .with("SLUG4RUST_REPORT", REPORT)
            .with("SLUG4RUST_PROFILE", "scoped"),
        leaked(FakeReportSink::refusing()),
    );

    // Act
    let code = main.run();

    // Assert
    assert_eq!(code, ExitCode::from(2));
}

#[test]
fn run_with_a_profile_named_runs_only_it_and_exits_0() {
    // Arrange
    let sink = leaked(FakeReportSink::new());
    let main = profile_main(
        FakeEnvironment::new()
            .with("SLUG4RUST_REPORT", REPORT)
            .with("SLUG4RUST_PROFILE", "scoped"),
        sink,
    );

    // Act
    let code = main.run();

    // Assert
    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(
        sink.written()[0].1,
        "{\n  \"version\": 1,\n  \"profiles\": [\n    {\n      \"profile\": \"scoped\",\n      \"seed\": 2026,\n      \"failure\": null,\n      \"scopes\": [\n        {\n          \"slot\": 0,\n          \"name\": \"node\",\n          \"number\": 1,\n          \"parent\": null\n        }\n      ]\n    }\n  ]\n}\n"
    );
}

#[test]
fn run_with_an_unknown_profile_named_exits_2_and_writes_nothing() {
    // Arrange
    let sink = leaked(FakeReportSink::new());
    let main = profile_main(
        FakeEnvironment::new()
            .with("SLUG4RUST_REPORT", REPORT)
            .with("SLUG4RUST_PROFILE", "missing"),
        sink,
    );

    // Act
    let code = main.run();

    // Assert
    assert_eq!(code, ExitCode::from(2));
    assert_eq!(sink.written(), Vec::new());
}

#[test]
fn run_with_no_report_path_exits_2_and_writes_nothing() {
    // Arrange
    let sink = leaked(FakeReportSink::new());
    let main = profile_main(FakeEnvironment::new(), sink);

    // Act
    let code = main.run();

    // Assert
    assert_eq!(code, ExitCode::from(2));
    assert_eq!(sink.written(), Vec::new());
}
