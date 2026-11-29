# Releases and Changesets

Submit changes through a pull request to `main`. Its `required` GitHub Actions
check must pass against the current base, and review conversations must be
resolved before merging. The protection applies to administrators too. Force
pushes and branch deletion are blocked; published `v*` tags cannot be changed or
deleted. The generated Version Packages PR follows the same merge gate.

Changesets owns versions and notes through the private `@lapismd/jj-store` npm
package. It synchronizes the 19 workspace Cargo packages, separate embedded
RustFS package, four native bundles and Linux multi-architecture image. The npm
package is never published.

The Linux image includes the exact paired `jj-store-rustfs` helper, defaults to
the authenticated `serve-hosted` profile on port 8080 and persists its complete
installation under `/data`. Container acceptance proves a non-root read-only
root filesystem, loopback-only child storage, external HTTPS authority and a
cold restart from the same volume without reinjecting the operator token.

## Prepare

1. Run `pnpm changeset` for package, behavior or distribution changes. Select
   the coordination package. Documentation-only changes need no note.
2. The Changesets workflow creates **Version Packages**. `pnpm release:version`
   updates manifests, internal dependency versions, lockfiles and changelog.
   Merge after CI passes.
3. The orchestrator dispatches full qualification for the selected source and
   version. Publication stops on source mismatch, drift or failed qualification.

Initial 0.1.0 publication is the explicit bootstrap exception to pending notes.
Subsequent code changes require a Changesets note.

Generated `changeset-release/main` PRs and Dependabot-authored `dependabot/` PRs
do not need spec, milestone, evidence or additional Changesets edits. The
Changesets exemption follows lapis-notes; jj-store extends it to Dependabot.
Static spec validation, formatting, package checks and all impact-selected test
lanes still run. Dependabot already skips progress, spec-first and Changesets
intent gates while selected functional lanes remain required. It ignores
`changesets/action` so grouped Actions updates cannot replace the contracted
v1.9.0 release pin, and version-independent documentation topics fingerprint
implementation sources rather than dependency pins so ordinary Cargo version
bumps do not fail closed on stale review acknowledgements. The release workflow
explicitly dispatches all standard checks for Version Packages; version
automation does not generate spec evidence. Ordinary PRs retain the spec and
evidence requirements, and publication always requires qualification.

## CI and full qualification

PRs plan one source, then run formatting, governance, tooling, selected Rust and
affected web checks independently. Every selected lane remains mandatory in the
final protected gate. Server, CLI and capture package tests (including unit
tests, except two required HTTP fixture captures), embedded RustFS, native
platforms and cold application acceptance run in full qualification. Affected
web checks include all three Storybook shards, both served-browser shards,
static catalog and dual-engine Help; the protected `required` check rejects any
failed or missing UI job. Main pushes always run all standard checks. Cargo
metadata selects changed standard packages plus reverse dependencies, including
development, optional, target-specific and build edges. Manifests, lockfiles, CI
configuration, fixtures and unknown inputs broaden selection. Clippy, doctests
and archives use the same selected packages. The plan summary lists excluded
full-qualification packages and selection reasons.

Archives carry source/package/test inventories and a digest. Partition coverage
must be complete and disjoint; only verified empty partitions may run no tests.
Dependency caches remain separate by platform, toolchain, profile and cohort.
Successful PR builds populate their isolated PR cache; shared-main writes
require both a main workflow context and source verified on canonical main.
Arbitrary qualification refs restore only. Summaries record cache matches and
job/step timings; a restored cache never substitutes for tests.

To repair UI acceptance independently, build fresh inputs and run only the UI
suite at an exact source SHA:

```sh
gh workflow run ci-ui.yml --ref main -f source=COMMIT_SHA
```

This shares the PR suite and reports each of its seven jobs independently. It
does not require or trigger full qualification. Keep the coordinator idle while
focusing on suite repairs. Its inputs are scoped to this run and attempt, with
source/checksum verification; they cannot authorize release artifact reuse. The
coordinator inherits core UI acceptance from its standard gate and does not
repeat those tests. Full qualification remains required for publication.

For standard checks or explicitly requested full qualification, run:

```sh
gh workflow run ci.yml --ref main -f all_checks=true
gh workflow run ci-heavy.yml --ref main -f ref=COMMIT_SHA
```

Omitting `ref` qualifies the workflow's selected revision. Qualification pins
that revision once and starts standard checks and independent heavy producers in
parallel. Independent suites continue after failures, while missing build inputs
block their consumers. Full validation is also scheduled daily at 02:17 UTC on
canonical main, with its own non-canceling concurrency group. The separate
`publish-release.yml` workflow calls this complete qualification at its exact
source SHA before any publication. Changesets release orchestration remains
disabled until initial qualification is ready; running qualification alone does
not publish anything.

Source Storybook starts without waiting for artifacts. Static catalog generation
is independent of Rust preview compilation; app/Help wait only for their tools,
fixtures and web assets. These partitions retain all seven UI test jobs once.
Node-only jobs omit Rust/JJ/Python and sibling AI installation. Archived Rust
consumers retain source fixtures, JJ, Python and pinned Nextest, but derive
package selection from archive metadata and skip Cargo fetch, compiler
components, offline-governance provisioning and sibling npm installation. Rust
producers restore their dependency cache before fetching locked packages.

Ordinary Rust uploads logs, inventories, JUnit and timing reports on every
outcome, separately from the uncompressed executable archive upload. The
protected gate downloads all four shard reports and rejects absent, duplicate,
foreign-source/attempt and incomplete execution evidence. Verified empty
partitions remain valid; an entirely empty selected Rust execution fails.

Nightly/manual diagnostics execute the four registered quarantine bodies three
times with retries off, preserving any failed repetition and its reports. These
jobs are explicitly advisory and separate from complete qualification; they do
not re-enable quarantines or certify repaired product behavior. The canonical
human registers retain ownership and re-enable criteria. Scheduled diagnostic
failures remain visible in job results and `qualification-results-quarantine-*`.

`ci-health.yml` checks freshness every six hours and after full qualification
completes on main. It requires an eligible attempt within 30 hours and a
complete success within 48 hours. A successful manual run on main counts when
the complete gate confirms that the tested source matches the dispatch SHA. It
can clear an older scheduled failure. A later failed scheduled attempt turns
health red again. Cross-run consumers still require the successful standard
gate. Same-run consumers can start after source resolution and their actual
producers; the final complete gate still requires standard checks and every
heavy lane.

Rollout remains broad: narrower UI/backend family selection and measured shard
or cache experiments must wait for a complete hosted full run and corresponding
coverage evidence. Local tooling results alone do not satisfy that prerequisite.

Six workflows can also run independently: `ci-heavy-backend.yml`,
`ci-heavy-contracts.yml`, `ci-heavy-storage.yml`, `ci-heavy-ui.yml`,
`ci-heavy-cold.yml` and `ci-heavy-native.yml`. For each, provide the exact
source and the coordinator's producer run/attempt:

```sh
gh workflow run ci-heavy-ui.yml --ref main \
  -f source=COMMIT_SHA -f producer_run=RUN_ID -f producer_attempt=1
```

Storage defaults to both embedded and external acceptance; its internal `lane`
input also lets the coordinator start external checks before runtime
compilation. All standalone suites verify the successful standard gate and
relevant producer jobs. Artifacts use attempt-specific names and checksummed
source receipts. A failed unrelated suite does not prevent reusing successfully
produced inputs. Expired or mismatched artifacts fail; start fresh full
qualification to replace them. Standalone results do not replace the publication
gate.

Retry failed tests through the standalone suite using the original successful
producer attempt. A failed producer needs a fresh coordinator invocation:
GitHub's partial coordinator rerun increments the attempt and cannot mix earlier
source, gate or payload artifacts into that new attempt.

Compare `qualification-results-*` artifacts and job summaries. Archive consumers
reuse compilation; API contracts, native checks and embedded-storage test
binaries still compile locally, so those reruns are not execution-only
measurements. Reports retain command logs, available JUnit/Playwright results,
source/runner identity and job/step timings. Creation-to-start timing is
scheduler waiting and can include workflow concurrency queues. Runner-only
queueing and dependency waits remain unknown without readiness timestamps.
Native reports separate Cargo target preparation from completed libtest
execution. Runner minutes count parallel execution separately from elapsed
duration. Download completed-run job timestamps when measuring cache-save steps
that execute after a job's report snapshot.

During the explicitly authorized CI rollout, administrator enforcement may be
disabled only around each verified direct main push. Snapshot protection first,
restore it immediately even after push failure, and verify the restored state.
PR requirements, required checks and tag immutability remain configured.

Run 38700726811 passed standard checks at `199969c8` but failed heavy shard 5.
Run 38716420649 subsequently passed standard checks and built heavy artifacts in
17m15s, then failed `kingfisher_redacts_secrets_and_normalizes_workspace_paths`
on the obsolete `mongodb-kingfisher@2.7.0` identity expectation. Its other
shards were canceled and downstream qualification did not run. These remain
historical failures; restructuring does not qualify those gaps or promote M30 to
Done.

The
[parallel-suite measurements](../spec/src/history/2026/10/15/E-CI-SUITES-MEASURE-001/index.md)
record coordinator run 38730859426 at `2d9cdf20` and six independent reruns
using its verified producer attempt. The coordinator took 53m18s and 265.92
runner-minutes. All producers, API contracts, storage acceptance and native
platforms passed. Backend and UI failures remain; cold browser fixture setup
failed before tests with `agent commands require a JJ workspace`. Profile
restart and real-RustFS Git round-trip passed. These results do not establish
release qualification. Earlier runs that skipped downstream suites are not
complete performance baselines.

## Initial Cargo bootstrap

Initial crates.io creation requires a short-lived API token. Verify all
artifacts first, then authenticate outside the checkout. Publish the verified
archives in dependency order with `pnpm release:registry -- --publish`. That
publishes the `jj-store` command and the crates it links. `jj-history-service`,
`jj-vault`, `tauri-plugin-jj-store`, and `jj-store-embedded-rustfs` stay off
crates.io; applications consume them from the git repository.

Configure every crate's trusted publisher for `stevejuma/jj-store`, workflow
`publish-release.yml` and environment `release`, then enforce trusted
publishing. Remove local bootstrap credentials and revoke the token. Subsequent
releases use OIDC temporary credentials; the jj-acp token is not reusable.

## Verify and recover

Crates, tags and release assets are immutable. Existing downloaded package bytes
must match candidate archives. Different contents and yanked versions stop
publication. After a failed or lost acknowledgement, inspect the original source
and registry before retrying; a timeout does not prove rejection.

Keep the original source and artifacts and resume the same version with an
explicit qualified-release workflow run. Publish only missing packages/assets.
Different source needs a new Changesets version. Never move a version tag or
overwrite an asset.

Each supported target publishes a complete `.tar.gz` bundle and a standalone
`jj-store-<version>-<target>` server executable. Both have individual checksum
files and entries in `SHA256SUMS`. Prefer the bundle for ordinary installation
because the standalone executable does not include the matching browser, Help,
custom client or embedded RustFS helper. After verifying a standalone download,
set its executable bit before use.

Verify release-asset checksums before extraction or execution. Verify the image
digest and signature:

```sh
cosign verify ghcr.io/stevejuma/jj-store@sha256:DIGEST \
  --certificate-identity-regexp '^https://github.com/stevejuma/jj-store/.github/workflows/publish-release.yml@refs/heads/main$' \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com
```

GHCR visibility must be public and anonymous pulls must succeed before release
completion. `latest` advances only after publication gates pass. Record
remaining platform, provider and desktop gates in release notes and the
milestone ledger.

Every successful canonical `main` check publishes the independently built
multi-architecture development image as immutable `sha-<first 12 source hex>`
and rolling `main` tags. Architecture staging tags append `-amd64` or `-arm64`.
They pass container acceptance and vulnerability scanning, but they do not
replace complete release qualification. The qualified release image receives the
exact immutable Git version tag (for example `v0.1.0`) and only then advances
`latest`; use the version tag or digest for production and recovery.

## Bounded compilation-cache experiment

The standard workflow exposes an optional branch-only `cache_trial` dispatch. It
runs standard checks first, warms isolated source-specific dependency and
sccache caches, then runs three matched warm builds per backend on Ubuntu 22.04.
Measured caches are restore-only. Every sample runs strict Clippy, doctests and
archive creation; inventories must match and both backend builds pass their
ordinary tests. The result compares complete build-job medians, including setup,
cache and artifact overhead. Adopt sccache only at a 10% or better improvement.
The trial does not schedule heavy tests, publish releases or alter main caches.

```sh
gh workflow run ci.yml --ref codex/ci-portability-and-bootstrap \
  -f all_checks=true -f cache_trial=true
```

The `cache-trial-decision` artifact and job summary retain matched timings and
the decision; per-sample artifacts retain inventory and sccache statistics.
Normal checks continue to use rust-cache alone until that decision is verified.
