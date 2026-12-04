---
schema: 1
id: E-HOSTED-HISTORY-IMPORT-CI-005
---

# E-HOSTED-HISTORY-IMPORT-CI-005

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-HISTORY-IMPORT-CI-005
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M18.10
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-COLLAB-018
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-04
<!-- /evidence-field -->

<!-- evidence-field:revision markdown -->
## Revision

Enclosing Jujutsu change pnlukrtq
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- crates/jj-store-server/src/history_import/hosted.rs
- crates/jj-store-server/src/history_import/hosted/tests.rs
- docs/maintenance/coverage.json
- spec/src/current/contracts/collaboration/09-explicit-inactive-history-import.md
- spec/src/current/progress/M18/history/M18.10/index.md
- spec/src/history/2026/12/04/SUMMARY.nav.md
- spec/src/history/2026/12/04/index.md
- spec/src/history/2026/12/04/E-HOSTED-HISTORY-IMPORT-CI-005/SUMMARY.nav.md
- spec/src/history/2026/12/04/E-HOSTED-HISTORY-IMPORT-CI-005/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-server/src/history_import/hosted/tests.rs#hosted_uploads_are_scoped_sanitized_and_receipt_backed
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
gh api --allow-escape-sequences repos/stevejuma/jj-store/actions/jobs/144704511054/logs
```

**Notes**

The affected backend shard for e69d0672 passed 637 of 638 tests. Hosted preview returned Unavailable because the same state path was passed as both workspace and home. The sanitizer rejects duplicate replacement scopes before loading its scanner.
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
pnpm dev:cargo -- fmt --all --check
pnpm docs:review configuration 'Reviewed hosted import sanitization. Distinct redaction scopes are derived from server process state; installation and capture configuration are unchanged.'
pnpm docs:review
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
```

**Notes**

The hosted reader gives the sanitizer distinct server-owned scopes. The existing three-source regression now checks server state path redaction in addition to credential redaction. Native execution remains a hosted CI gate because the local build volume is below the repository disk floor.
<!-- /run -->
<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Run the exact hosted import regression on the corrected Rust source.
- Qualify independent CLI and authenticated browser clients through native restart with real RustFS.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

Rust 1.99.0, the pinned lapis-agent-redaction transcript policy and Kingfisher Scanner 1.4.0.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Codex and Cursor JSONL, OpenCode single-session JSONL, and sanitized HistoryPreviewPage evidence.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Hosted history sanitization initialization and the repository-scoped upload regression. Unrelated browser and Rust lanes are outside this correction.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Verify the corrected native test, then retain the real RustFS acceptance gate.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-COLLAB-018 specifies distinct server-owned redaction scopes and server state path redaction.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M18.10 remains In progress pending hosted native and real RustFS qualification.

```
<!-- /evidence-field -->

