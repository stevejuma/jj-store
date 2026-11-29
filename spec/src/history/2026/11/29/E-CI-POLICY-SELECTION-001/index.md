---
schema: 1
id: E-CI-POLICY-SELECTION-001
---

# E-CI-POLICY-SELECTION-001

<!-- evidence-field:id markdown -->
## Id

E-CI-POLICY-SELECTION-001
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
- spec/src/history/2026/11/29/E-CI-POLICY-SELECTION-001/index.md
- spec/src/history/2026/11/29/E-CI-POLICY-SELECTION-001/SUMMARY.nav.md
- spec/src/history/2026/11/29/SUMMARY.nav.md
- spec/src/history/2026/11/29/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/ci-selection.test.mjs#reviewed policy tooling changes stay light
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
node --test --test-name-pattern="reviewed policy tooling changes stay light" scripts/ci-selection.test.mjs
```

**Notes**

The fail-first regression failed 0/1 at `scripts/ci-plan.mjs`: changing the
selector itself still selected Rust and every UI product lane.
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
node --test --test-name-pattern="reviewed policy tooling changes stay light" scripts/ci-selection.test.mjs
```

**Notes**

The exact regression passed 1/1. The selector and its own test now select no
Rust, backend, web, Storybook, catalog, Help or application-browser lane.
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
TMPDIR=/private/tmp GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=commit.gpgsign GIT_CONFIG_VALUE_0=false node --test scripts/ci*.test.mjs scripts/validation.test.mjs scripts/release.test.mjs scripts/automation-governance.test.mjs
```

**Notes**

All 102 CI selection, workflow, aggregation, validation, release and automation
regressions passed. Unknown scripts and explicit full execution remain broad.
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
pnpm exec spec-validator validate --only governance,summary,fileLimits,verification --json
```

**Notes**

All four validators passed with no findings across 4,762 chapters and 212
requirements.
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
pnpm exec prettier --check scripts/ci-plan.mjs scripts/ci-selection.test.mjs spec/src/current/contracts/architecture/31-ci-execution.md spec/src/current/governance/06-verification-scope.md spec/src/current/governance/qualification-change-reviews.md spec/src/current/governance/spec-governance.md spec/src/current/progress/M30/index.md
```

**Notes**

All changed implementation and canonical pages use repository formatting.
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

Spec-first passed for two protected implementation files mapped to four
canonical chapters.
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

Progress governance passed for 187 tasks and 1,091 evidence records. The M30
milestone remains In progress.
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

CI selection schema version 2 is unchanged. The bounded policy-tool inventory
now includes the selector and its exact regression suite.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Pull requests changing only reviewed release, image, selector and selector-test
scripts retain formatting, tooling, specification/governance and the aggregate
gate while selecting no product lane. Product paths, unknown scripts, main,
`all_checks` and qualification remain broad.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Observe PR #116 taking the lightweight hosted path, then merge it.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: The owning CI execution and verification-scope chapters now authorize exact selector-only changes to use the policy lane; product and qualification gates remain unchanged.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress pending the first public image and v0.2.0 publication; this correction changes only pull-request check selection.

```
<!-- /evidence-field -->
