---
schema: 1
id: E-CI-IMAGE-DBUS-RUNTIME-001
---

# E-CI-IMAGE-DBUS-RUNTIME-001

<!-- evidence-field:id markdown -->
## Id

E-CI-IMAGE-DBUS-RUNTIME-001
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

- Dockerfile
- scripts/image-workflows.test.mjs
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/governance/spec-governance.md
- spec/src/current/progress/M30/index.md
- spec/src/history/2026/11/29/E-CI-IMAGE-DBUS-RUNTIME-001/index.md
- spec/src/history/2026/11/29/E-CI-IMAGE-DBUS-RUNTIME-001/SUMMARY.nav.md
- spec/src/history/2026/11/29/SUMMARY.nav.md
- spec/src/history/2026/11/29/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/image-workflows.test.mjs#server container installs its runtime D-Bus library before dropping privileges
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
GitHub Actions run 46243394851, arm64 architecture job 141286744016
```

**Notes**

The corrected candidate export built and loaded successfully. Its first
container command then failed because `/usr/local/bin/jj-store` required
`libdbus-1.so.3`, which the distroless runtime did not contain. The amd64 job
and the source-bound index promotion were cancelled after this exact failure.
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
node --test --test-name-pattern 'server container installs its runtime D-Bus library before dropping privileges' scripts/ci-workflows.test.mjs
```

**Notes**

The exact structural regression failed 0/1 before the repair because the
Dockerfile neither selected the pinned Debian runtime nor installed
`libdbus-1-3` before dropping privileges.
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
node --test --test-name-pattern 'server container installs its runtime D-Bus library before dropping privileges' scripts/ci-workflows.test.mjs
```

**Notes**

The exact regression passed 1/1 after selecting the digest-pinned Debian 12
slim runtime, installing CA certificates and `libdbus-1-3`, removing apt lists
and retaining numeric non-root execution.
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
node --test --test-name-pattern 'server container installs its runtime D-Bus library before dropping privileges' scripts/image-workflows.test.mjs
node --test scripts/ci-workflows.test.mjs scripts/image-workflows.test.mjs scripts/release.test.mjs
pnpm check:architecture
pnpm test:governance
actionlint .github/workflows/publish-main-image.yml .github/workflows/publish-release.yml
pnpm check:dependency-intake
```

**Notes**

The regression remained 1/1 after moving it into the image-workflow module.
The combined workflow surface passed 16/16, the architecture boundary passed
for 2,120 modules, governance passed 123/123, both publication workflows passed
actionlint and dependency intake remained valid.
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
pnpm check:progress
```

**Notes**

The progress checker rejected a passing evidence result that still listed the
hosted image and qualified release gaps. The evidence result is pending until
those external publication gates complete.
<!-- /run -->

<!-- run -->
### Run 6

```yaml
result: fail
failures: 4
hasNote: true
noteEncoding: markdown
```

```shell
pnpm format:check
pnpm spec:validate
```

**Notes**

The formatter found two files needing mechanical formatting. After formatting,
spec validation found the architecture and M30 chapters over the 400-line
limit. Tightening only the new release wording restored both exact limits.
<!-- /run -->

<!-- run -->
### Run 7

```yaml
result: fail
failures: 2
hasNote: true
noteEncoding: markdown
```

```shell
pnpm spec:first
pnpm spec:first
```

**Notes**

The first review correctly rejected an unchanged-contract confirmation with
pending hosted gates. The changed contract review then exposed the workflow
test's mapped governance chapter, which was updated before the final rerun.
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
pnpm format:check
pnpm check:progress
pnpm spec:validate
pnpm spec:first
```

**Notes**

Formatting, the 187-task/1,085-evidence progress ledger, all eight specification
validators over 4,750 chapters and 212 requirements, and spec-first coverage
for both protected files and mapped canonical chapters passed.
<!-- /run -->

<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Pass protected hosted checks and both architecture container acceptance/Trivy lanes.
- Publish and verify the signed rolling index and the qualified Cargo/native/GitHub release.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

Debian 12 slim index `sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e`;
hosted arm64 runner image `ubuntu22-arm64` version `20261122.201.1`.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

The OCI runtime base and installed shared-library set change. Package, archive,
registry-tag, repository, API and persisted data formats remain unchanged.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Make the published Linux server executable loadable on amd64 and arm64 while
preserving the existing non-root/read-only acceptance, scanning, signing and
immutable source/index publication gates.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Merge a protected hosted pass, then require the fresh rolling image and full
qualified release to complete from that exact source.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-ARCH-005 now names the pinned Debian and D-Bus runtime boundary and
  requires pre-publication server execution on every architecture. Publication
  authority, source identity and supported deployment topology remain unchanged.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress until hosted image acceptance, signed index
  promotion and the qualified cross-registry release complete.
```
<!-- /evidence-field -->
