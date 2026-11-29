---
schema: 1
id: E-CI-POLICY-LINE-LIMIT-001
---

# E-CI-POLICY-LINE-LIMIT-001

<!-- evidence-field:id markdown -->
## Id

E-CI-POLICY-LINE-LIMIT-001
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

- scripts/ci-selection.test.mjs
- spec/src/history/2026/11/29/E-CI-POLICY-LINE-LIMIT-001/index.md
- spec/src/history/2026/11/29/E-CI-POLICY-LINE-LIMIT-001/SUMMARY.nav.md
- spec/src/history/2026/11/29/SUMMARY.nav.md
- spec/src/history/2026/11/29/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/ci-selection.test.mjs#release and image tooling changes stay light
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
gh run view 46285749421 -R stevejuma/jj-store --log-failed
```

**Notes**

The first lightweight hosted run skipped every Rust/UI product lane but failed
the policy gate because `ci-selection.test.mjs` had 504 counted lines versus the
500-line architecture limit.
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
node --test --test-name-pattern="release and image tooling changes stay light" scripts/ci-selection.test.mjs
```

**Notes**

The original release/image selector regression passed 1/1 after extracting only
its repeated light-plan assertions.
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
node --test --test-name-pattern="reviewed policy tooling changes stay light" scripts/ci-selection.test.mjs
```

**Notes**

The selector-self regression passed 1/1 through the same assertion helper.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:architecture
```

**Notes**

Architecture validation passed for 2,120 modules. The selector regression file
is 496 counted lines, below its 500-line boundary.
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

All 107 policy/tooling regressions passed after the test-only refactor. No Rust
build or UI acceptance ran.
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

Spec-first passed for the single protected test file with the unchanged-contract
evidence record.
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

Progress governance passed for 187 tasks and 1,093 evidence records.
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

All four validators passed with no findings across 4,766 chapters and 212
requirements.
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

No production or persisted format changes. This is a test-only helper refactor.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

The existing release/image and selector-only plans retain their exact assertions
through one private helper. Product selection, workflow behavior and required
gates are unchanged from the preceding policy commits.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Observe the corrected lightweight hosted run, merge PR #116 and verify the next
main image publication.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: The private test helper preserves the existing CI selection contract and only restores the repository file-size gate.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress pending the exact-source development image and coordinated v0.2.0 publication.

```
<!-- /evidence-field -->
