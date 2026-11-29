---
schema: 1
id: E-CI-MAIN-IMAGE-SCAN-001
---

# E-CI-MAIN-IMAGE-SCAN-001

<!-- evidence-field:id markdown -->
## Id

E-CI-MAIN-IMAGE-SCAN-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M30
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-ARCH-005
- JST-GOV-003
- JST-GOV-007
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
- scripts/ci-plan.mjs
- scripts/ci-selection.test.mjs
- scripts/image-workflows.test.mjs
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/contracts/architecture/31-ci-execution.md
- spec/src/current/governance/06-verification-scope.md
- spec/src/current/governance/qualification-change-reviews.md
- spec/src/current/governance/spec-governance.md
- spec/src/current/progress/M30/index.md
- spec/src/history/2026/11/29/E-CI-MAIN-IMAGE-SCAN-001/index.md
- spec/src/history/2026/11/29/E-CI-MAIN-IMAGE-SCAN-001/SUMMARY.nav.md
- spec/src/history/2026/11/29/SUMMARY.nav.md
- spec/src/history/2026/11/29/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/image-workflows.test.mjs#development scans are advisory while release scans remain blocking
- scripts/ci-selection.test.mjs#release and image tooling changes stay light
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
node --test --test-name-pattern="development scans are advisory while release scans remain blocking" scripts/image-workflows.test.mjs
```

**Notes**

The fail-first regression failed 0/1 because the main-image Trivy step had no
advisory continuation, matching hosted run 46282889891's post-acceptance block.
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
node --test --test-name-pattern="release and image tooling changes stay light" scripts/ci-selection.test.mjs
```

**Notes**

The fail-first selector regression failed 0/1 because the main-image workflow
still selected every Rust and UI product lane.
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
node --test --test-name-pattern="development scans are advisory while release scans remain blocking" scripts/image-workflows.test.mjs
```

**Notes**

The exact scan-policy regression passed 1/1. The main scan remains visible and
advisory; the qualified release scan remains blocking.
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
node --test --test-name-pattern="release and image tooling changes stay light" scripts/ci-selection.test.mjs
```

**Notes**

The exact selector regression passed 1/1. The reviewed main-image workflow
selects no Rust, backend, web or UI product lane by itself.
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
TMPDIR=/private/tmp GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=commit.gpgsign GIT_CONFIG_VALUE_0=false node --test scripts/ci*.test.mjs scripts/image-workflows.test.mjs scripts/validation.test.mjs scripts/release.test.mjs scripts/automation-governance.test.mjs
```

**Notes**

All 107 CI, image, workflow, aggregation, validation, release and automation
regressions passed without a Rust build or UI acceptance run.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first
```

**Notes**

Spec-first passed for four protected implementation/workflow files mapped to
five canonical chapters.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
```

**Notes**

Progress governance passed for 187 tasks and 1,092 evidence records. M30 stays
In progress.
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
pnpm exec spec-validator validate --only governance,summary,fileLimits,verification --json
```

**Notes**

All four validators passed with no findings across 4,764 chapters and 212
requirements. Both edited 400-line canonical pages remain within their limit.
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
pnpm exec prettier --check .github/workflows/publish-main-image.yml scripts/ci-plan.mjs scripts/ci-selection.test.mjs scripts/image-workflows.test.mjs spec/src/current/contracts/architecture/23-public-distribution.md spec/src/current/contracts/architecture/31-ci-execution.md spec/src/current/governance/06-verification-scope.md spec/src/current/governance/qualification-change-reviews.md spec/src/current/governance/spec-governance.md spec/src/current/progress/M30/index.md
```

**Notes**

All changed workflow, implementation and canonical pages use repository format.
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

Node 26.13.1, pnpm 10.32.1, Jujutsu 0.45.1 and
`@lapismd/spec-validator` 0.2.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

CI selection schema version 2 and image tags remain unchanged. Only the
main-image vulnerability admission and reviewed policy inventory change.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Every canonical main image still builds both architectures, passes container
acceptance, runs Trivy, publishes signed architecture images and produces signed
`sha-<12>` and `main` indexes. HIGH/CRITICAL findings are advisory only here.
Qualified release scanning remains blocking and controls version/`latest` tags.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Merge PR #116 and verify anonymous pulls for the exact source and `main` tags.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: The main development publisher now reports vulnerability findings without blocking; the owning CI chapter and verification scope retain blocking release qualification.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress until the exact-source development image and coordinated v0.2.0 release are publicly verified.

```
<!-- /evidence-field -->
