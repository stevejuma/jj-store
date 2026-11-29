---
schema: 1
id: E-CI-MAIN-IMAGE-PUSH-001
---

# E-CI-MAIN-IMAGE-PUSH-001

<!-- evidence-field:id markdown -->
## Id

E-CI-MAIN-IMAGE-PUSH-001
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

- .github/workflows/publish-main-image.yml
- scripts/ci-workflows.test.mjs
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/contracts/architecture/31-ci-execution.md
- spec/src/current/governance/spec-governance.md
- spec/src/current/progress/M30/index.md
- spec/src/history/2026/11/29/E-CI-MAIN-IMAGE-PUSH-001/index.md
- spec/src/history/2026/11/29/E-CI-MAIN-IMAGE-PUSH-001/SUMMARY.nav.md
- spec/src/history/2026/11/29/SUMMARY.nav.md
- spec/src/history/2026/11/29/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/ci-workflows.test.mjs#successful main builds publish bounded source and rolling image tags
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
node --test --test-name-pattern="successful main builds publish" scripts/ci-workflows.test.mjs
```

**Notes**

The previous exact regression passed 1/1 and confirmed the publisher waited for
a successful `PR checks` workflow run before building the source image.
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
node --test --test-name-pattern="every main push publishes" scripts/ci-workflows.test.mjs
```

**Notes**

The fail-first regression failed 0/1 because the workflow had no direct main
push trigger and still derived its source from `workflow_run`.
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
node --test --test-name-pattern="every main push publishes" scripts/ci-workflows.test.mjs
```

**Notes**

The exact regression passed 1/1. Every canonical main push now supplies
`github.sha` directly; no standard or qualification workflow result admits the
publisher.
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
node --test scripts/ci-workflows.test.mjs scripts/image-workflows.test.mjs scripts/release.test.mjs
```

**Notes**

The complete directly affected workflow, container and release-tag surface
passed 17/17.
<!-- /run -->

<!-- run -->
### Run 5

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
actionlint .github/workflows/publish-main-image.yml
TMPDIR=/private/tmp GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=commit.gpgsign GIT_CONFIG_VALUE_0=false pnpm release:check
```

**Notes**

The workflow passed actionlint. Release governance passed 98/98 and all 28
Cargo packages retained admitted dependencies and contained compilation inputs.
<!-- /run -->

<!-- run -->
### Run 6

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
pnpm check:architecture
```

**Notes**

The first architecture run rejected 503 counted lines in
`scripts/ci-workflows.test.mjs`, three over its 500-line policy. The equivalent
trigger, source and checkout assertions were compacted without removing a
contract check.
<!-- /run -->

<!-- run -->
### Run 7

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
node --test --test-name-pattern="every main push publishes" scripts/ci-workflows.test.mjs
pnpm check:architecture
```

**Notes**

The exact regression passed 1/1 after compaction and architecture passed for
2,120 modules.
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
pnpm test:governance
pnpm exec spec-validator doctor --json
pnpm spec:search --semantic "direct main push short SHA development image qualified release"
pnpm check:dependency-intake
```

**Notes**

Governance passed 123/123 and dependency intake passed 34/34 plus the workspace
source-owned registry check. Spec Validator doctor passed required wiring with
the existing script-alias advisory; semantic QMD search returned the updated
owning public-distribution chapter.
<!-- /run -->

<!-- run -->
### Run 9

```yaml
result: fail
failures: 3
hasNote: true
noteEncoding: markdown
```

```shell
pnpm format:check
```

**Notes**

The first final policy run found Prettier drift in the publisher workflow,
public-distribution chapter and M30 table. Prettier rewrote only those three
files; behavior and evidence content were unchanged.
<!-- /run -->

<!-- run -->
### Run 10

```yaml
result: fail
failures: 3
hasNote: true
noteEncoding: markdown
```

```shell
pnpm check:progress
```

**Notes**

Progress validation found that three earlier image evidence records cite the
existing workflow regression by its original name. The new assertions retain
that stable test identity so historical evidence remains resolvable.
<!-- /run -->

<!-- run -->
### Run 11

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
node --test --test-name-pattern="successful main builds publish" scripts/ci-workflows.test.mjs
pnpm format:check
pnpm check:progress
pnpm spec:validate
pnpm spec:first
```

**Notes**

The restored exact regression passed 1/1. Final formatting passed; progress
validated 187 tasks and 1,088 evidence records; specification validation passed
8 validators across 4,756 chapters and 212 requirements; and spec-first passed
for two protected files and three canonical chapters.
<!-- /run -->

<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Pass protected hosted checks and publish the first direct-push image.
- Verify the immutable short-SHA and rolling `main` indexes publicly.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

Node 26.13.1; pnpm 10.32.1; `@lapismd/spec-validator` 0.2.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

The main publisher trigger changes from completed `PR checks` workflow runs to
direct canonical-main pushes. Existing `sha-<first-12-source-hex>`, architecture,
rolling `main`, provenance, SBOM and signature formats remain unchanged.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Start a source-bound multi-architecture development image for every commit that
lands on main, independently of standard and complete qualification. Preserve
image-local build, container acceptance, vulnerability, attestation and signing
gates; keep version and `latest` promotion exclusive to qualified releases.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Pass hosted validation, merge and verify the first direct-push image by its
short source tag and rolling `main` digest.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-ARCH-005 now requires every canonical main push to start its
  source-bound development image directly instead of waiting for standard CI;
  qualified version and latest promotion remain independently gated.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress until the direct-push image is verified and the
  coordinated Cargo, native archive and GitHub release gates complete.

```
<!-- /evidence-field -->

