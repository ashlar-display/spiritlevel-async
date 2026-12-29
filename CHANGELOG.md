# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Breaking changes

- **hdmi-hal's `TmdsVideo` has no `character_rate_khz` any more.** `tmds_character_rate_khz`,
  re-exported here beside `TmdsVideo`, gives the same rate: replace `video.character_rate_khz()`
  by `tmds_character_rate_khz(video.pixel_clock_khz, video.color_format, video.color_depth)`.

### Changed

- `ForumBlocks` is display-types' type, re-exported through spiritlevel from the same path with
  the same variants. What each rule gives is documented on `SinkTmdsFacts::from_hdmi_forum_with`.

### Fixed

- **The README's "Verifying releases" says how releases were published**, where it still
  described the first release and trusted publishing as yet to happen.

## [0.3.0] - 2026-12-23

### Breaking changes

- **Requires spiritlevel 0.4** (the requirement was `0.3`), and the `culvert-async` feature
  requires culvert-async 0.6 (was `0.5`).

### Added

- `ForumBlocks`, re-exported from spiritlevel, and with it the sink facts from both HDMI
  Forum blocks (feature `display-types`): `SinkTmdsFacts::from_hdmi_forum(hf_scdb, hf_vsdb)`
  and `from_hdmi_forum_with`. A sink may declare its capabilities in either block, so
  `SinkTmdsFacts::from` on the HF-SCDB alone reports no SCDC for a sink with only an
  HF-VSDB.
- With the `culvert-async` feature, `SendTmdsScdc` for culvert-async's `SendScdc<T>` and a
  borrow of it, and `SendScdc` re-exported: code bounded by the `Send` twins needs no
  wrapper of its own, and with culvert-async's `plumbob-async` feature, enabled by the
  caller, one client serves FRL training and TMDS bring-up there.

### Internal

- Mutation testing (cargo-mutants) runs the shared workflow in `ashlar-display/.github`: on
  pull requests for the changed lines, weekly in full.

## [0.2.0] - 2026-12-21

### Breaking changes

- **Requires spiritlevel 0.3 and hdmi-hal-async 0.5** (the requirements were `0.2` and
  `0.4`). The procedures and types spiritlevel-async drives and re-exports are theirs, and
  through them display-types 0.8: spiritlevel-async builds alongside piaf 0.11 and
  concordance 0.5.
- **The `culvert-async` feature requires culvert-async 0.5** (the requirement was `0.4.1`).

### Internal

- Tests run against culvert 0.5 and maquette 0.2.

- Coverage runs the shared steps in `ashlar-display/.github`, and the ratchet commit is signed.
- Coverage runs in its own `coverage.yml`.
- Release Tag and Publish use the shared workflows from `ashlar-display/.github`. Release
  Tag waits for CI and coverage; publish runs `ci.yml` itself on the release tag and refuses
  a git dependency. Releases verify with `gh attestation verify` as before.
- **Release Prep calls the shared workflow in `ashlar-display/.github`** (pinned to v1.0.0),
  which the crates keep in one place. Besides `cargo semver-checks`, it finds breaking changes
  that the check cannot see: a public dependency whose requirement no longer accepts a release
  the last one accepted, and a `### Breaking changes` heading under `[Unreleased]`; either one
  makes the release at least minor. A requested minor bump is no longer refused for a breaking
  change, and the checkout keeps no git credentials while the crate builds.

## [0.1.0] - 2026-11-25

### Added

- `TmdsScdc`, the async SCDC trait spiritlevel's procedures need, and its `Send` twin
  `SendTmdsScdc`, through whose blanket implementation every `SendTmdsScdc` is a `TmdsScdc`.
- `TmdsLink`, the async driver: spiritlevel's bring-up, tear-down, reconnect check and
  quick restore over an async `TmdsScdc`, `TmdsPhy` and `Delay`, a `Clock` and an optional
  `Cancel` flag, each in a plain and a `_with_events` form, with `with_cancel`,
  `into_parts` and accessors for the parts. Its futures are `Send` when the SCDC, PHY and
  delay are bounded by the `Send` twins and the clock, the cancel flag and the event
  callback are `Send`.
- The `culvert-async` feature: `TmdsScdc` for culvert-async's `Scdc<T>` and `&mut Scdc<T>`,
  with errors in spiritlevel's `CulvertError`.
- Re-exports of spiritlevel's link parameters, settings, outcomes and events, and of the
  hdmi-hal-async traits and types the API uses (and, with `culvert-async`, culvert-async's
  client, errors and transports).

### Internal

- CI: format, clippy and tests with default features, without them and with
  `culvert-async`; docs with every feature and `-D warnings`, as docs.rs builds them;
  `no_std` builds for the bare `thumbv7em-none-eabi` target and the
  `x86_64-unknown-uefi` and `aarch64-unknown-uefi` targets in the same feature sets; a
  read-only token except where the coverage job opens its PR. On `main`, CI fails when
  `Cargo.toml` has a `[patch]` section.
- MSRV check: `cargo msrv verify` runs the tests per feature set and the `no_std` builds
  without default features for each bare target on the `rust-version` in `Cargo.toml` (1.85).
- Tests: the driver over scripted doubles that suspend, a compile-time check that every
  procedure's future is `Send` over the twins, and, with `culvert-async`, each procedure
  run through spiritlevel's sync driver and this crate's against maquette's simulated
  sink, with equal results, events and transcripts.
- Coverage ratchet: CI measures line coverage, the `culvert-async` adapter included,
  against `.coverage-baseline` and opens a PR when it rises.
- Weekly RustSec audit, a weekly docs build as docs.rs does it (nightly, `--cfg docsrs`),
  and Dependabot for the workflow pins and `Cargo.lock`.
- Release workflows (release-prep, release-tag, publish) as in the other crates, with a
  first-release path: release-prep releases the version in `Cargo.toml` when the crate is
  not on crates.io yet, and publish uses a first-publish token where trusted publishing is
  not yet possible. publish's verify and MSRV jobs mirror CI and fail on a `[patch]`.
