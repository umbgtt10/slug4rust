# ADR-FirstRunRunsTwice

## Status

- **Status:** Accepted
- **Date:** 2026-12-07

## Context

A profile whose run is not deterministic -- a randomly seeded `HashMap`, a thread, an uninitialised order -- gives a
different instruction count on every run, and a gate over it fails at random.

## Decision

The first time a profile is measured in a workspace -- no figure of it in the budget -- the subcommand runs it **twice**
and refuses figures that differ, naming the profile and the figures that moved, as "unable to measure" (exit 2).

## Forcing constraints / Evidence

stingy4rust's profiles are deterministic by construction and its spike checked the reports twice by hand; here the
check is built in, at the one moment it costs least: before a budget exists to be flaky.

## Rejected alternatives

- **Every run twice**: doubles a gate that is already 20 to 50 times slower than natively.
- **Never**: the first sign of nondeterminism would be a red gate on an unrelated change.

## Consequences

`record` of a new profile takes two runs. Nondeterminism a profile acquires later shows as an over or a gain that a
re-run does not reproduce; the report says to run `check` twice when a figure moves with nothing changed.
