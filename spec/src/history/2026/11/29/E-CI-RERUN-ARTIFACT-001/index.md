---
schema: 1
id: E-CI-RERUN-ARTIFACT-001
---

# E-CI-RERUN-ARTIFACT-001

<!-- evidence-field:id markdown -->
## Id

E-CI-RERUN-ARTIFACT-001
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

- .github/workflows/ci-ui.yml
- scripts/ci-ui-producer.mjs
- scripts/ci-ui.test.mjs
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/contracts/architecture/31-ci-execution.md
- spec/src/current/governance/spec-governance.md
- spec/src/current/progress/M30/index.md
- spec/src/history/2026/11/29/E-CI-RERUN-ARTIFACT-001/index.md
- spec/src/history/2026/11/29/E-CI-RERUN-ARTIFACT-001/SUMMARY.nav.md
- spec/src/history/2026/11/29/SUMMARY.nav.md
- spec/src/history/2026/11/29/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/ci-ui.test.mjs#failed-only UI reruns reuse each successful producer's original attempt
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
GitHub Actions run 46259095795 attempt 1, job 141335031004
```

**Notes**

All other protected lanes passed. Static catalog browser acceptance reported
`Failed to fetch`; the same cold local catalog target passed 1/1, so the
unchanged commit received a failed-only hosted rerun.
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
GitHub Actions run 46259095795 attempt 2, job 141342992738
```

**Notes**

GitHub retained the successful attempt-1 catalog producer but incremented the
rerun consumer to attempt 2. The consumer failed before browser execution with
`Download of qualification-ui-catalog-2 failed: gh 1`; only the exact
`qualification-ui-catalog-1` and `ui-catalog-1` producer artifacts existed.
<!-- /run -->

<!-- run -->
### Run 3

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
node --test --test-name-pattern="failed-only UI reruns" scripts/ci-ui.test.mjs
```

**Notes**

The fail-first regression failed 0/1 because same-run UI admission required the
producer attempt to equal the newer consumer attempt and the producer jobs did
not export their original attempt.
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
node --test --test-name-pattern="failed-only UI reruns" scripts/ci-ui.test.mjs
```

**Notes**

The exact regression passed 1/1. App/Help and catalog consumers now receive the
successful producer job's stored attempt; admission still requires the exact
same run, source, receipt and a producer attempt no newer than the consumer.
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
node --test scripts/ci-ui.test.mjs scripts/ci-artifacts.test.mjs scripts/ci-evidence.test.mjs scripts/ci-workflows.test.mjs
GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=commit.gpgsign GIT_CONFIG_VALUE_0=false node --test --test-name-pattern="cold CI workspace preparation" scripts/ci-evidence.test.mjs
```

**Notes**

The first wider run passed every affected test except the disposable Git fixture,
which inherited local 1Password signing and could not create its temporary
commit. Disabling signing only for the fixture exposed macOS's `/var` versus
`/private/var` temporary-directory alias. Neither failure involved the changed
workflow or admission logic.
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
TMPDIR=/private/tmp GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=commit.gpgsign GIT_CONFIG_VALUE_0=false node --test --test-name-pattern="cold CI workspace preparation" scripts/ci-evidence.test.mjs
TMPDIR=/private/tmp GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=commit.gpgsign GIT_CONFIG_VALUE_0=false node --test scripts/ci-ui.test.mjs scripts/ci-artifacts.test.mjs scripts/ci-evidence.test.mjs scripts/ci-workflows.test.mjs
```

**Notes**

The isolated fixture passed 1/1 and the complete directly affected CI tooling
surface passed 37/37 without changing persistent Git or signing configuration.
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
TMPDIR=/private/tmp GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=commit.gpgsign GIT_CONFIG_VALUE_0=false pnpm release:check
pnpm check:architecture
pnpm test:governance
actionlint .github/workflows/ci-ui.yml .github/workflows/ci-heavy-ui.yml
pnpm exec spec-validator doctor --json
pnpm exec spec-validator search --semantic "failed-only UI rerun producer artifact attempt"
```

**Notes**

Release and workflow checks passed 98/98 plus all 28 Cargo package boundaries;
architecture passed for 2,120 modules; governance passed 123/123 plus dependency
intake 34/34; both affected workflows passed actionlint. Spec Validator doctor
passed all required wiring and QMD returned the updated owning chapter; its
existing script-alias difference remained an advisory warning.
<!-- /run -->

<!-- run -->
### Run 8

```yaml
result: fail
failures: 3
hasNote: true
noteEncoding: markdown
```

```shell
pnpm format:check
pnpm spec:first
```

**Notes**

The first completed-evidence policy pass found formatting drift in the M30
ledger and required explicit protected-topic mappings for the updated public
distribution and governance chapters. The governing text and implementation
were unchanged by these mechanical corrections.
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
pnpm check:progress
pnpm spec:validate
pnpm spec:first
pnpm check:dependency-intake
```

**Notes**

Formatting passed; progress validated 187 tasks and 1,087 evidence records;
specification validation passed all 8 validators across 4,754 chapters and 212
requirements; spec-first passed all 3 protected files and 3 canonical chapters;
dependency intake passed 34/34.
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
pnpm format:check
pnpm check:progress
pnpm spec:validate
pnpm spec:first
```

**Notes**

A concurrent recheck was invalid because all four wrappers share one remote
Docker validation lease. Specification validation completed successfully; the
other three wrappers were rejected by the lease before their checks ran.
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
pnpm format:check
pnpm check:progress
pnpm spec:validate
pnpm spec:first
```

**Notes**

The supported serial recheck passed all four gates with the same Run 9 counts.
The failed parallel scheduling attempt changed no repository or persistent
validator state.
<!-- /run -->

<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Pass protected hosted checks on the repaired PR head.
- Publish and verify the rolling image and coordinated `v0.2.0` release.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

Node 26.13.1 locally and 22.23.5 on the hosted rerun; pnpm 10.32.1;
actionlint 1.7.12; `@lapismd/spec-validator` 0.2.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

GitHub Actions same-run producer/consumer attempt wiring changes. Artifact names,
receipt schema, product APIs, packages, repository data and release formats remain
unchanged.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Preserve the original successful UI or catalog producer attempt when GitHub reruns
only a failed dependent consumer, without allowing cross-run, future-attempt,
failed-producer or source-mismatched artifact reuse.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Update PR #112, pass fresh protected checks, then merge and qualify the rolling
image and `v0.2.0` release from the exact repaired main SHA.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-ARCH-005 now requires failed-only UI reruns to retain the exact attempt
  that produced successful same-run artifacts instead of relabeling them with the
  newer consumer attempt; all existing source, receipt and producer gates remain.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress until protected hosted validation, signed rolling
  image promotion and the coordinated Cargo/native/GitHub release complete.

```
<!-- /evidence-field -->

