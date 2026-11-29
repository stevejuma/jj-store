---
schema: 1
id: E-DEPENDENCY-AUTOMATION-014
---

# E-DEPENDENCY-AUTOMATION-014

<!-- evidence-field:id markdown -->
## Id

E-DEPENDENCY-AUTOMATION-014
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M30
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-CLI-004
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

- scripts/build-storage-lock.py
- scripts/build-storage.test.mjs
- spec/src/current/contracts/cli/39-development-build-storage.md
- spec/src/current/governance/spec-governance.md
- spec/src/history/2026/11/29/E-DEPENDENCY-AUTOMATION-014/index.md
- spec/src/history/2026/11/29/E-DEPENDENCY-AUTOMATION-014/SUMMARY.nav.md
- spec/src/history/2026/11/29/SUMMARY.nav.md
- spec/src/history/2026/11/29/index.md
- spec/src/history/2026/11/SUMMARY.nav.md
- spec/src/history/2026/11/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/build-storage.test.mjs#unrelated lsof warnings do not block proof for
  the selected target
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
node --test --test-name-pattern "unrelated lsof warnings do not block proof for the selected target" scripts/build-storage.test.mjs
```

**Notes**

The exact regression failed before the implementation change because the fake
`lsof` emitted an unrelated overlay-filesystem warning unless called with
warning suppression. Cleanup refused the selected target with exit code 75.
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
node --test --test-name-pattern "unrelated lsof warnings do not block proof for the selected target" scripts/build-storage.test.mjs
node --test scripts/build-storage.test.mjs
```

**Notes**

The exact warning-suppression regression passed 1/1 and the complete storage
cleanup suite passed 12/12. Existing selected-target consumer and inspection
failure refusals remain covered without weakening their assertions.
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
pnpm exec spec-validator doctor
pnpm spec:search --semantic "build storage cleanup lsof inspection warnings"
```

**Notes**

Doctor passed 41 checks with the known script-alias warning, and native QMD
semantic search returned the JST-CLI-004 development-build-storage contract as
the primary result before the contract update.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:build-storage
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:governance
JJ_STORE_VALIDATION_RUNTIME=native pnpm release:check
```

**Notes**

The complete build-storage and managed-Cargo lane passed 17/17, the complete
governance tooling lane passed 123/123, and release and CI tooling passed 97/97.
The macOS native runs used canonical temporary paths and disabled inherited Git
commit signing only inside disposable fixtures.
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

lsof as supplied by the validation host; Python 3; Node.js 22.22.0.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No authoritative, portable or persisted product format changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Suppress unrelated filesystem warnings during scoped `lsof` inspection while
retaining fail-closed selected-target inspection and active-consumer handling.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Require complete green hosted checks, then merge the dependency consolidation
and verify the signed multi-platform main container image.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-CLI-004 now distinguishes suppressed warnings about unrelated
  filesystems from selected-target inspection failures, which still refuse
  cleanup.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress; the exact hosted tooling regression is fixed
  locally, while complete hosted, image and deployment qualification remains.
```
<!-- /evidence-field -->
