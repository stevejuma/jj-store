---
schema: 1
id: E-CI-RELEASE-ARCHIVE-TIMEOUT-002
---

# E-CI-RELEASE-ARCHIVE-TIMEOUT-002

<!-- evidence-field:id markdown -->
## Id

E-CI-RELEASE-ARCHIVE-TIMEOUT-002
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

2026-12-05
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- .github/workflows/publish-release.yml
- scripts/ci-workflows.test.mjs
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/governance/qualification-change-reviews.md
- spec/src/current/verification/public-distribution.md
- spec/src/history/2026/12/05/E-CI-RELEASE-ARCHIVE-TIMEOUT-002/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/ci-workflows.test.mjs#manual and release qualification pin one source and require every lane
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
GitHub Actions run 47456811938 archive matrix on 7226b095093a5330b1c68a0cf6fb6cc23581fb36
```

**Notes**

Complete qualification and the Linux amd64, Linux arm64 and macOS Apple Silicon
archives passed. macOS Intel started at 2026-12-05T01:27:01Z and was canceled at
2026-12-05T05:27:20Z by the 240-minute archive ceiling while compiling embedded
RustFS. Packages, images, crates, checksums and the public GitHub Release stayed
fail closed and did not publish.
<!-- /run -->

<!-- run -->
### Run 2

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
node --test --test-name-pattern='manual and release qualification pin one source and require every lane' scripts/ci-workflows.test.mjs
```

**Notes**

The exact policy regression failed 0/1 before the workflow repair with
`240 !== 480`.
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
node --test --test-name-pattern='manual and release qualification pin one source and require every lane' scripts/ci-workflows.test.mjs
node --test scripts/ci-workflows.test.mjs
actionlint .github/workflows/publish-release.yml
node scripts/web-architecture.mjs
pnpm exec prettier --check <changed workflow, policy and specification files>
pnpm exec spec-validator validate --json
```

**Notes**

The exact regression passed 1/1, the complete parsed workflow-policy suite
passed 9/9, Actionlint accepted the release workflow, the architecture audit
passed 2,141 modules, every changed file passed Prettier and all eight static
specification validators passed across 4,890 chapters and 213 requirements.
<!-- /run -->

<!-- run -->
### Run 4

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
pnpm check:progress
```

**Notes**

The repository validation wrapper could not acquire its disposable Docker lease
because stale container `jj-store-validation-lease-001ff6589b6f2aeb` already
owned the exact name, and the remote Docker context did not answer bounded
cleanup. This is an execution-environment collision rather than a product or
policy failure; the protected hosted check remains the merge gate.
<!-- /run -->

<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pass
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

[]
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

jj-store 0.4.0 source 7226b095093a5330b1c68a0cf6fb6cc23581fb36;
GitHub Actions archive ceiling 480 minutes.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No package, archive, container, manifest, API or persisted-data format changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Extend only the four-platform qualified archive job ceiling. Source admission,
matrix contents, compilation commands, artifact assertions and dependent
publication gates remain unchanged.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Pass protected checks, merge the repair, then rerun and complete the immutable
versioned release before deployment.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-ARCH-005 now records the eight-hour qualified archive ceiling and
  retains its fail-closed publication effect.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress until protected CI and a complete exact-source
  release produce every native bundle, crate, image and GitHub asset.
```
<!-- /evidence-field -->
