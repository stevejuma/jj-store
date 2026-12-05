---
schema: 1
id: E-CI-DOC-REVIEW-SCOPE-001
---

# E-CI-DOC-REVIEW-SCOPE-001

<!-- evidence-field:id markdown -->
## Id

E-CI-DOC-REVIEW-SCOPE-001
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

2026-12-05
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- scripts/ci-plan.mjs
- scripts/ci-doc-review-scope.test.mjs
- spec/src/current/contracts/architecture/31-ci-execution.md
- spec/src/current/governance/06-verification-scope.md
- spec/src/current/progress/M30/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/ci-doc-review-scope.test.mjs#documentation review receipts preserve the actual server change scope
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
node --test --test-name-pattern='documentation review receipts preserve' scripts/ci-selection.test.mjs
```

**Notes**

Before changing the selector, the new case failed because a review-only change
selected Rust. Hosted PR #140 run 47520113547 likewise recorded unknown
ownership for `docs/maintenance/coverage.json` and selected 27 Rust packages.
The focused regression was subsequently moved to its own file to keep the
existing selection tests within the architecture limit.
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
node --test scripts/ci-doc-review-scope.test.mjs
```

**Notes**

The focused regression passed 1/1. Metadata alone selects no product jobs. With
the server and CLI paths from #140, it selects only `jj-store` and
`jj-store-server` for Rust tests and leaves the existing browser, Help and
contract selections intact. Shared Cargo inputs and full checks stay broad.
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
TMPDIR=/private/tmp node --test --test-reporter=dot scripts/ci*.test.mjs scripts/validation.test.mjs scripts/release.test.mjs scripts/automation-governance.test.mjs
pnpm docs:review
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:architecture
```

**Notes**

The CI, validation and release tooling suite passed 107/107. The documentation
review and architecture checks also passed. The first local suite had one existing workspace
fixture failure because macOS exposes its temp path under both `/var` and
`/private/var`. The exact case and the full suite passed with a canonical temp
directory. No test was skipped or weakened.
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

Node 24.15.0 and spec-validator 0.2.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Selection schema version 2 and all evidence and publication formats are unchanged.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Only the exact documentation review manifest and its CI regression join the
bounded policy path list. The existing required preflight and Pages checks
remain. Product, shared-build, unknown and full selections still follow their
existing rules. Product suites and image publication are outside this local
selector qualification.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Verify the hosted protected PR check and monitor a subsequent mixed server PR.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: The CI execution and verification-scope chapters classify one documentation review manifest explicitly while retaining product and release gates.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains in progress because this change qualifies PR selection only. Hosted timing, build caching and public release acceptance remain independent.

```
<!-- /evidence-field -->

