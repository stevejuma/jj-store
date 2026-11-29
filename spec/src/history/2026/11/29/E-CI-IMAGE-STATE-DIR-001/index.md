---
schema: 1
id: E-CI-IMAGE-STATE-DIR-001
---

# E-CI-IMAGE-STATE-DIR-001

<!-- evidence-field:id markdown -->
## Id

E-CI-IMAGE-STATE-DIR-001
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
- spec/src/history/2026/11/29/E-CI-IMAGE-STATE-DIR-001/index.md
- spec/src/history/2026/11/29/E-CI-IMAGE-STATE-DIR-001/SUMMARY.nav.md
- spec/src/history/2026/11/29/SUMMARY.nav.md
- spec/src/history/2026/11/29/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/image-workflows.test.mjs#server container leaves the registry state directory for explicit initialization
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: fail
failures: 2
hasNote: true
noteEncoding: markdown
```

```shell
GitHub Actions run 46254948568, amd64 and arm64 architecture jobs
```

**Notes**

Both candidate images built, then `container-acceptance.py` failed at the first
`registry init` because the image's `WORKDIR` had already created the mounted
authoritative state directory. Scan, push, signing and index promotion were skipped.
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
node --test --test-name-pattern 'server container leaves the registry state directory for explicit initialization' scripts/image-workflows.test.mjs
```

**Notes**

The exact structural regression failed 0/1 before the repair because the
Dockerfile selected `/var/lib/jj-store` as its working directory.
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
node --test --test-name-pattern 'server container leaves the registry state directory for explicit initialization' scripts/image-workflows.test.mjs
```

**Notes**

The exact regression passed 1/1 after selecting `/` as the working directory.
Absolute configuration/state paths, numeric non-root execution and explicit
`registry init` semantics remain unchanged.
<!-- /run -->

<!-- run -->
### Run 4

```yaml
result: fail
failures: 3
hasNote: true
noteEncoding: markdown
```

```shell
pnpm release:check
pnpm test:governance
pnpm format:check
```

**Notes**

These three commands were incorrectly started alongside `pnpm check:architecture`.
The architecture lane passed for 2,120 modules; the others lost the validation
harness's single remote lease and exited before their product checks. They were
rerun serially rather than treated as product failures.
<!-- /run -->

<!-- run -->
### Run 5

```yaml
result: fail
failures: 2
hasNote: true
noteEncoding: markdown
```

```shell
pnpm format:check
```

**Notes**

The serial formatter found the architecture and M30 chapters needing mechanical
wrapping. Formatting initially raised each to 401 lines; tightening the new wording
returned both to the governed 400-line limit.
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
node --test scripts/image-workflows.test.mjs
pnpm release:check
pnpm check:architecture
pnpm test:governance
pnpm format:check
pnpm check:progress
pnpm spec:validate
pnpm spec:first
pnpm check:dependency-intake
```

**Notes**

Image regressions passed 3/3, release/workflow checks passed 97/97 plus all 28
package boundaries, architecture passed for 2,120 modules, governance passed
123/123 plus dependency intake 34/34, and formatting passed. The 187-task/
1,086-evidence ledger, eight validators over 4,752 chapters and 212 requirements,
two protected-file/spec-first mappings, and workspace dependency intake passed.
<!-- /run -->

<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Pass protected hosted checks and both architecture acceptance/Trivy lanes.
- Publish and verify the signed rolling image and qualified Cargo/native/GitHub release.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

Source `d703289d3f144cd12fee0becffd0f97785f9e42c`; Debian 12 slim index
`sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e`.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

The OCI working-directory metadata changes. Package, archive, registry-tag,
repository, API and persisted data formats remain unchanged.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Keep a fresh mounted registry volume absent until explicit initialization while
preserving the image's absolute runtime paths, non-root identity and read-only gate.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Complete local checks, merge a protected hosted pass, then qualify and publish
the rolling image and `v0.2.0` release from the repaired exact main source.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-ARCH-005 now forbids image construction from precreating the authoritative
  registry state directory; explicit initialization and all existing publication gates remain.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress until protected image acceptance, signed rolling
  index promotion and the coordinated Cargo/native/GitHub release complete.
```
<!-- /evidence-field -->
