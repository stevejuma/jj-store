---
schema: 1
id: E-CARGO-RELEASE-SURFACES-001
---

# E-CARGO-RELEASE-SURFACES-001

<!-- evidence-field:id markdown -->
## Id

E-CARGO-RELEASE-SURFACES-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M30
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-ARCH-005
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-11-29
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- .github/versioning-runtime.json
- Cargo.lock
- Cargo.toml
- crates/jj-store-jj/tests/fixtures/store-consumer/Cargo.lock
- crates/jj-store-jj/tests/fixtures/store-consumer/Cargo.toml
- crates/jj-work/Cargo.toml
- crates/jj-work/README.md
- scripts/check-boundaries.mjs
- scripts/ci-selection.test.mjs
- scripts/governance.test.mjs
- scripts/release-finalize.mjs
- scripts/release-metadata.mjs
- scripts/release-registry-client.mjs
- scripts/release-registry.mjs
- scripts/release.test.mjs
- spec/src/current/contracts/jj-integration/01-native-jj-integration.md
- spec/src/current/contracts/projects/01-native-projects-and-tasks.md
- spec/src/current/contracts/architecture/07-native-workstore.md
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/governance/10-native-workstore.md
- spec/src/current/governance/spec-governance.md
- spec/src/current/progress/M30/index.md
- spec/src/history/2026/11/29/E-CARGO-RELEASE-SURFACES-001/index.md
- spec/src/history/2026/11/29/E-CARGO-RELEASE-SURFACES-001/SUMMARY.nav.md
- spec/src/history/2026/11/29/SUMMARY.nav.md
- spec/src/history/2026/11/29/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/release.test.mjs#coordinated release uses repository-owned Cargo package names
- scripts/release.test.mjs#GitHub release notes link native downloads and every Cargo package
- scripts/release.test.mjs#Cargo publication rejects a package name owned by another repository
- scripts/ci-selection.test.mjs#real read-index and model impacts preserve the agreed standard cohort
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
node --test --test-name-pattern='coordinated release uses repository-owned Cargo package names' scripts/release.test.mjs
```

**Notes**

The fail-first regression failed 0/1 because the coordinated graph still exposed
`jj-work`. crates.io reports that name as another repository's 0.1.0 package,
so jj-store could not publish it truthfully or claim its existing download.
<!-- /run -->

<!-- run -->
### Run 2

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
node --test --test-name-pattern='coordinated release uses|GitHub release notes|Cargo publication rejects' scripts/release.test.mjs
```

**Notes**

All three exact regressions passed. The package graph publishes
`jj-store-work`, retains the source/library alias `jj_work`, rejects names owned
by another repository, and renders version-bound links for four native bundles,
four standalone servers, the qualified image and every published crate archive.
<!-- /run -->

<!-- run -->
### Run 3

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
node --test scripts/release.test.mjs scripts/governance.test.mjs
node scripts/check-boundaries.mjs
node --test --test-name-pattern='real read-index and model impacts' scripts/ci-selection.test.mjs
```

**Notes**

Release and governance checks passed 38/38, all 27 Cargo package boundaries
passed, and the exact CI selection regression passed 1/1 after preserving the
renamed package's alphabetic cohort identity.
<!-- /run -->

<!-- run -->
### Run 4

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
pnpm dev:cargo -- metadata --locked --offline --no-deps --format-version 1
node --input-type=module -e 'import {metadata,publishablePackages} from "./scripts/release-metadata.mjs"; import {assertCrateNameAvailableOrOwned} from "./scripts/release-registry-client.mjs"; for (const item of publishablePackages(metadata())) await assertCrateNameAvailableOrOwned(item.name)'
```

**Notes**

Locked metadata accepted the renamed package identity. All 24 intended public
package names were absent from crates.io or owned by this repository. The live
inventory also found zero jj-store-owned published versions, zero GitHub tags
and zero GitHub Releases; no historical release is eligible for backfill.
<!-- /run -->

<!-- run -->
### Run 5

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
pnpm dev:cargo -- check -p jj-store-work
```

**Notes**

The repository's governed build wrapper stopped before compilation because only
9.3 GiB was free against its 30 GiB minimum. Its governed idle-target cleanup
recovered the current workspace target to 13.9 GiB, still below the minimum.
Hosted Rust qualification remains required; the guard was not bypassed.
<!-- /run -->

<!-- run -->
### Run 6

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
pnpm release:check
```

**Notes**

The coordinated release gate passed 101/101 and all 28 Cargo package checks.
Its report is `.local/validation/runs/jj-store-validation-42075d28-6671-476b-b9af-123ba811458d`.
<!-- /run -->

<!-- run -->
### Run 7

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
pnpm test:governance
```

**Notes**

The dependency-intake cohort failed 1/34 because the intentional
`release-metadata.mjs` change had not refreshed its source-bound digest. The
remaining 33 intake tests passed. A pre-test retry also exhausted Docker disk
while installing dependencies; only unused validation caches were reclaimed.
<!-- /run -->

<!-- run -->
### Run 8

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
node --test --test-name-pattern='complete Node22 script recipe remains source-bound' scripts/dependency-automation/version-runtime.test.mjs
pnpm test:governance
```

**Notes**

The refreshed immutable source digest passed the exact regression 1/1. The
complete rerun passed dependency intake 34/34 and repository governance 123/123;
its report is `.local/validation/runs/jj-store-validation-69e9b6f1-4594-4052-b7d6-0e73a1fc62c3`.
<!-- /run -->

<!-- run -->
### Run 9

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
pnpm format:check
pnpm check:architecture
pnpm check:progress
pnpm spec:validate
pnpm spec:first
```

**Notes**

Formatting, the 2,121-module architecture boundary, progress for 187 tasks and
1,089 evidence records, and all 8 specification validators passed. Spec-first
initially exposed two missing mapped confirmations; after adding the precise
unchanged JJ integration and WorkStore confirmations, it passed all 15 protected
files across 6 canonical chapters.
<!-- /run -->

<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Complete hosted Rust checks in the pull request workflow.
- Merge the release repair and run qualified `v0.2.0` publication.
- Verify crates.io, GitHub assets and notes, and version/`latest` image tags.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

jj-store 0.2.0; Rust 1.99; Node 26.13.1; pnpm 10.32.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

The public Cargo package name changes from unavailable `jj-work` to
`jj-store-work`; the Rust library remains `jj_work`. Release notes gain stable
version-bound native, container, package and `.crate` links. Stored repository,
manifest, WAL, API and command formats remain unchanged.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Make the first coordinated Cargo/GitHub release publishable without claiming an
unrelated crate, fail closed on future name collisions, and expose direct
downloads for every qualified public artifact.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Complete local policy/package gates, merge through protected CI, then dispatch
and verify the qualified `v0.2.0` release.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-ARCH-005 now reserves repository-owned Cargo names and requires
  GitHub notes to link every published crate, native bundle and server.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress until hosted qualification and the first actual
  coordinated Cargo, GitHub asset and container release complete.

```
<!-- /evidence-field -->
