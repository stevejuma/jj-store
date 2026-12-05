---
schema: 1
id: E-HOSTED-HISTORY-PREVIEW-CANCEL-002
---

# E-HOSTED-HISTORY-PREVIEW-CANCEL-002

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-HISTORY-PREVIEW-CANCEL-002
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M18.10
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-CLI-001
- JST-DOC-002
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

- crates/jj-store-cli/src/agent_commands/history/tests.rs
- crates/jj-store-server/src/history_import/hosted/tests.rs
- docs/maintenance/coverage.json
- spec/src/current/contracts/documentation/14-hosted-deployment.md
- spec/src/history/2026/12/05/E-HOSTED-HISTORY-PREVIEW-CANCEL-002/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-cli/src/agent_commands/history/tests.rs#failed_hosted_preview_page_is_canceled_before_returning
- crates/jj-store-server/src/history_import/hosted/tests.rs#failed_hosted_preview_is_evicted_without_client_cancel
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
GitHub Actions PR checks run 47510519971, Build affected backend tests
```

**Notes**

Targeted Rust compilation stopped before shard execution with six unresolved
names in the new CLI regression: `Client`, `Connection`, `Duration`,
`HistoryPreviewHandle` and `preview_entries`. The test module needed explicit
imports from its parent module. The downstream required-evidence job then had no
producer inventory; it was a consequence of this compile failure.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm format:rust:check
pnpm docs:review cli "Reviewed explicit test-module imports for hosted preview cleanup; public CLI syntax, installation, and working guides remain unchanged."
pnpm docs:review
```

**Notes**

Rust formatting passed. The scoped CLI review refreshed the source fingerprint
after confirming that explicit test imports do not change public CLI syntax or
guidance, and the complete mapped-source documentation review passed.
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
pnpm dev:disk
```

**Notes**

The governed report showed 4.3 GiB free against the 30 GiB build floor, so no
local Rust compilation was started. Hosted affected-backend CI remains the
compile and execution gate for the focused regression.
<!-- /run -->

<!-- run -->
### Run 4

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
GitHub Actions PR checks run 47511904861, Affected backend tests shard 2/2
```

**Notes**

The corrected CLI test module compiled, the affected-backend builder passed and
644 of 645 shard tests passed. The new server eviction regression alone exceeded
its five-second polling bound under full shard load and failed at
`hosted/tests.rs:81`. Its eviction, one-shot error and stale-handle assertions
remain unchanged; the wait now uses the existing 180-second hosted preview
parsing bound.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm format:rust:check
pnpm docs:review configuration "Reviewed the hosted eviction regression polling bound; server configuration, environment, and lifecycle guidance remain unchanged."
pnpm docs:review
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
```

**Notes**

Rust formatting, both scoped and complete documentation review, and the
append-only progress gate passed. Spec-first remains intentionally pending until
the corrected hosted regression completes successfully.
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
GitHub Actions PR checks run 47515236134 on cecc3dd8cd18c31115e25bcb3ebde4ef162a4446
```

**Notes**

The affected-backend builder passed, both generated affected-backend execution
shards passed, and Application browser shard 2/2 passed. The focused server
eviction regression executed successfully under full shard load with its
behavior assertions unchanged.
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
pnpm exec spec-validator doctor --json
pnpm docs:review
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first --base main --head @
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:validate --only governance,summary,fileLimits,verification
```

**Notes**

The installed and latest Deno-free spec-validator were both 0.2.1. Doctor
passed configuration, QMD and native-index checks; its only warning records this
repository's intentional validation-wrapper script aliases. Documentation
review, append-only progress, exact spec-first and all four selected static
validators passed after the JST-DOC-002 hosted-deployment acknowledgement.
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
jj rebase -b codex/hosted-history-preview-cleanup -o main@origin-https
pnpm docs:review
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first --base main --head @
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:validate --only governance,summary,fileLimits,verification
```

**Notes**

Rebased onto main `0f1ac181fec38dfb75269667645573451642ebb0` after hosted
session recovery merged. The two generated December navigation conflicts were
resolved as ordered unions retaining both preview-cancel records and both
session-recovery records. The hosted deployment chapter retains both contracts.
Complete mapped-source documentation review, append-only progress, exact
spec-first and the selected static validators passed on the combined tree.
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

jj-store 0.4.0 proof head cecc3dd8cd18c31115e25bcb3ebde4ef162a4446;
Rust toolchain 1.99.0; hosted protocol 1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No API, CLI, package, transcript, receipt or persisted-data format changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

This correction records the hosted validation failures discovered after
E-HOSTED-HISTORY-PREVIEW-CANCEL-001 was committed. The CLI regression imports
the private parent-module items it exercises. The server regression uses the
existing hosted preview parsing bound while preserving every behavior
assertion. Production behavior is unchanged.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Return to E-HOSTED-HISTORY-PREVIEW-CANCEL-001 for the separately retained
production CLI and real-RustFS acceptance gate.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: JST-CLI-001 already owns exact hosted preview cleanup, while JST-DOC-002
  confirms that the regression import and timing corrections leave server
  configuration, environment, lifecycle, public CLI syntax and deployment
  guidance unchanged. The retained live real-RustFS gate is not substituted.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M18.10 remains In progress until the rebuilt CLI and hosted browser
  pass against a restarted native service backed by real RustFS.
```
<!-- /evidence-field -->
