---
schema: 1
id: E-VERIFIED-BACKUP-CI-001
---

# E-VERIFIED-BACKUP-CI-001

<!-- evidence-field:id markdown -->
## Id

E-VERIFIED-BACKUP-CI-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M8a.5
- M8a.6
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-ADAPT-006
- JST-API-007
- JST-CLI-005
- JST-COMPAT-005
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-11-30
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- crates/jj-store-adapters/src/backup.rs
- crates/jj-store-adapters/tests/backup.rs
- crates/jj-store-cli/src/server_commands.rs
- crates/jj-store-cli/src/server_process.rs
- crates/jj-store-cli/tests/server_executable.rs
- crates/jj-store-http/src/contract/tests.rs
- crates/jj-store-http/src/dto.rs
- crates/jj-store-server/src/backup.rs
- crates/jj-store-server/src/process/backup.rs
- crates/jj-store-service/src/backup.rs
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-adapters/tests/backup.rs#verified_backup_preserves_all_heads_and_restores_manifest_last
- crates/jj-store-adapters/tests/backup.rs#restore_rejects_changed_object_version_before_manifest_publication
- crates/jj-store-cli/tests/server_executable.rs#hosted_backup_overlay_rejects_partial_configuration_and_never_persists
- crates/jj-store-cli/tests/server_executable.rs#offline_backup_restore_is_excluded_by_the_installation_lock
- crates/jj-store-http/src/dto.rs#bootstrap_snapshots_the_current_backup_worker_status
- crates/jj-store-http/src/contract/tests.rs#bootstrap_contract_separates_access_storage_catalog_and_backup_state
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
gh run view 46374756670 --json status,conclusion,headSha,url,jobs
```

**Notes**

PR run `46374756670` completed successfully at exact source
`3608ca114f3a32168d6e1f1b6659f8e278a4dab4`. The required aggregate, both
affected-backend shards, all four standard Rust shards, specification and
release policy, formatting, web and catalog checks, Storybook, application
browser, static catalog and Help browser jobs passed. The separate Pages build
for the same source also passed in run `46374756586`.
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
gh run view 46374756670 --job 141702422174 --log
gh run view 46374756670 --job 141702422196 --log
```

**Notes**

Affected-backend shard 1 ran 633 tests with 633 passing and shard 2 ran 638
tests with 638 passing. The targeted plan includes the verified multi-head
backup, changed-object restore rejection, hosted configuration and installation
lock regressions, plus the bootstrap backup-status snapshot and contract tests
named above.
<!-- /run -->

<!-- run -->
### Run 3

```yaml
result: fail
failures: 5
hasNote: true
noteEncoding: markdown
```

```shell
pnpm docs:check
pnpm check:progress
pnpm spec:validate
pnpm spec:first
pnpm format:check
```

**Notes**

The five repository validators were initially launched concurrently. Four were
rejected by the shared remote-Docker validation lease, while `check:progress`
correctly rejected a passing scoped record whose `Remaining` field still named
later milestone gates. No product, contract or hosted test failed. The record
now uses an empty scoped remainder and retains the later milestone gates in its
scope, next action and milestone review.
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
pnpm check:progress
pnpm docs:check
pnpm spec:validate
pnpm spec:first
pnpm format:check
```

**Notes**

The commands passed sequentially with the repository-owned validation lease.
Progress reported 190 tasks and 1,107 evidence records; documentation closure
validated 145 files, specification validation covered 8 validators, 4,800
chapters and 213 requirements, the spec-first gate found no protected source
change, and all matched files passed formatting.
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

jj-store 0.2.0; hosted source
`3608ca114f3a32168d6e1f1b6659f8e278a4dab4`; GitHub Actions runs
`46374756670` and `46374756586`.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No additional backup, restore, API, CLI, HTTP, browser or documentation format
changes; this record qualifies the already reviewed source head.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Closes the hosted compilation and regression gate for the verified generic-S3
backup and restore implementation on PR #119. It does not claim real-R2 transfer,
fresh-RustFS restore or production deployment acceptance.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Merge the qualified source, land the separately committed offline migration
capture on current main, publish the final multi-architecture image and run the
real R2 plus Coolify migration acceptance.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: This evidence-only change records the exact hosted result for the already reviewed JST-ADAPT-006, JST-API-007, JST-CLI-005 and JST-COMPAT-005 implementation.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M8a.5 and M8a.6 remain In progress until real R2 transfer, fresh embedded-RustFS restore and production acceptance pass.

```
<!-- /evidence-field -->
