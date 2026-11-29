---
schema: 1
id: E-CI-RELEASE-SELECTION-001
---

# E-CI-RELEASE-SELECTION-001

<!-- evidence-field:id markdown -->
## Id

E-CI-RELEASE-SELECTION-001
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

- scripts/ci-plan.mjs
- scripts/ci-selection.test.mjs
- spec/src/current/contracts/architecture/31-ci-execution.md
- spec/src/current/governance/06-verification-scope.md
- spec/src/current/governance/qualification-change-reviews.md
- spec/src/current/governance/spec-governance.md
- spec/src/current/progress/M30/index.md
- spec/src/history/2026/11/29/E-CI-RELEASE-SELECTION-001/index.md
- spec/src/history/2026/11/29/E-CI-RELEASE-SELECTION-001/SUMMARY.nav.md
- spec/src/history/2026/11/29/SUMMARY.nav.md
- spec/src/history/2026/11/29/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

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
node --input-type=module -e "import { impact } from './scripts/ci-plan.mjs'; const plan = impact(['scripts/container-acceptance.py','scripts/image-workflows.test.mjs']); console.log(JSON.stringify({rust:plan.rust,web:plan.web,backend:plan.backend,domains:plan.selection.domains,reasons:plan.reasons}, null, 2)); if (!plan.rust && !plan.web && !plan.backend) process.exit(0); process.exit(1)"
```

**Notes**

The exact PR #115 release-tool pair reproduced the defect: Rust, targeted
backend, web and all five UI domains were selected because every `scripts/`
path was classified as shared product infrastructure.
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
node --test --test-name-pattern='release and image tooling changes stay light' scripts/ci-selection.test.mjs
```

**Notes**

The fail-first regression failed 0/1 at `scripts/changeset-check.mjs`; the
planner still selected Rust and every product lane.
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
node --test --test-name-pattern='release and image tooling changes stay light' scripts/ci-selection.test.mjs
```

**Notes**

The exact regression passed 1/1. Fourteen bounded release/image tooling paths,
including the two PR #115 inputs, select no product lane by themselves. A mixed
Rust/tooling input still selects the complete Rust reverse closure and targeted
backend.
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
TMPDIR=/private/tmp GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=commit.gpgsign GIT_CONFIG_VALUE_0=false node --test scripts/ci*.test.mjs scripts/validation.test.mjs scripts/release.test.mjs scripts/automation-governance.test.mjs
```

**Notes**

All 101 CI selection, workflow, aggregation, validation, release and automation
regressions passed. Generic/unknown scripts and explicit full execution remain
broad; no Rust product build or browser suite ran.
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
pnpm release:check
```

**Notes**

The fresh Docker validation image built, but the configured eight-CPU container
could not start on the five-CPU daemon. The release test lane did not execute;
the unchanged command was rerun with the repository's explicit native runtime.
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
JJ_STORE_VALIDATION_RUNTIME=native TMPDIR=/private/tmp GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=commit.gpgsign GIT_CONFIG_VALUE_0=false pnpm release:check
```

**Notes**

All 99 release/CI/automation regressions and all 28 Cargo package dependency and
contained-input checks passed at coordinated version 0.2.0.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:architecture
```

**Notes**

Architecture validation passed for all 2,120 modules.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:governance
```

**Notes**

Governance passed 123/123 and dependency intake passed 34/34. The evidence
generator's unrelated navigation rewrites were restored before qualification.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm format:check
```

**Notes**

Rustfmt and repository Prettier checks passed for the complete tracked tree.
<!-- /run -->

<!-- run -->
### Run 10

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

All four validators passed with no findings across 4,758 chapters and 212
requirements.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first
```

**Notes**

Spec-first passed for two protected files mapped to four canonical chapters.
<!-- /run -->

<!-- run -->
### Run 12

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

Progress validation passed for 187 tasks and 1,089 evidence records.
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

CI selection schema version 2 is unchanged. Only the path-to-domain
classification for an explicit release/image tooling inventory changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Pull requests changing only the enumerated release/image scripts retain the
always-running formatting, tooling, specification/governance and aggregate
checks while selecting no Rust, targeted backend or UI product lane. Product
paths, unclassified scripts, main pushes, `all_checks` and qualification remain
fail-closed and broad. Pure `spec/` changes were already lightweight.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Land the selector change, then observe PR #115 or an equivalent exact
release-tooling change taking the lightweight hosted path.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: The pull-request path classification changes in the owning CI execution and verification-scope chapters; qualification and publication gates remain unchanged.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress pending the first public image and v0.2.0 publication; this slice changes only pull-request check selection.

```
<!-- /evidence-field -->

