---
schema: 1
id: E-OFFLINE-BACKUP-CREATE-VERIFY-001
---

# E-OFFLINE-BACKUP-CREATE-VERIFY-001

<!-- evidence-field:id markdown -->
## Id

E-OFFLINE-BACKUP-CREATE-VERIFY-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M8a.5
- M8a.6
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-ADAPT-006
- JST-CLI-005
- JST-COMPAT-005
- JST-DOC-002
- JST-SEC-006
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

- crates/jj-store-cli/help/server-commands.md
- crates/jj-store-cli/src/server_commands.rs
- crates/jj-store-cli/tests/server_executable.rs
- crates/jj-store-server/src/backup.rs
- docs/site/cli/jj-store.md
- docs/site/getting-started/hosted.md
- spec/src/current/progress/M8a/history/M8a.5/index.md
- spec/src/current/progress/M8a/history/M8a.6/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-cli/tests/server_executable.rs#offline_backup_create_is_excluded_by_the_installation_lock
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
pnpm docs:check
pnpm check:progress
pnpm spec:validate
pnpm spec:first
pnpm format:check
```

**Notes**

The rebased implementation passed documentation closure, progress,
specification validation, spec-first and formatting serially. Duplicate
parallel invocations were rejected by the active-run guard before executing
any product check.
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
pnpm validation:rust -- test -p jj-store-cli --test server_executable offline_backup_create_is_excluded_by_the_installation_lock --locked
```

**Notes**

The remote lane reached Cargo and exposed that the directory name is not the
package identity: the CLI package is `jj-store`, not `jj-store-cli`. No test ran.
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
pnpm validation:rust -- test -p jj-store --test server_executable offline_backup_create_is_excluded_by_the_installation_lock --locked
```

**Notes**

The exact remote regression passed once; 27 tests were filtered out. Report:
`jj-store-validation-fb4a2311-c25f-45c2-835e-6c3c05b47f77`.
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
pnpm validation:rust -- check -p jj-store-server -p jj-store --locked
```

**Notes**

Both affected packages passed the remote Cargo check. Report:
`jj-store-validation-d13076a0-a33e-4ee8-ad90-229d3d914b8c`.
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
pnpm docs:check
pnpm check:progress
pnpm spec:validate
pnpm spec:first
pnpm format:check
```

**Notes**

Documentation closure passed, then progress correctly rejected an attempted
edit to committed `E-OFFLINE-BACKUP-CREATE-001`. The edit was restored without
changing the original payload; this appended record preserves the new results.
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
pnpm progress:history
pnpm check:progress
pnpm docs:check
pnpm spec:validate
pnpm spec:first
pnpm format:check
```

**Notes**

The final evidence append, bounded history and navigation pass all consuming
document, progress, specification and formatting gates serially.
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

jj-store 0.2.0; Rust/Cargo 1.99.0; implementation source `9c7d25b3d82856d2459c7ad87a8d227260409781`.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No additional authority, inventory, certificate, restore-point, CLI or HTTP
format changes; this record qualifies the already reviewed implementation.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Closes the remote compilation, affected-package and exact installation-lock
regression gates for the offline verified capture command. It does not claim a
real R2 capture, fresh RustFS restore or production deployment acceptance.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Publish the verified slice, use its released multi-architecture image for the
non-destructive production capture, restore into fresh RustFS-primary storage
and complete deployment acceptance.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: This evidence-only append verifies the already reviewed JST-ADAPT-006 and JST-CLI-005 offline capture contract without changing authority or destination policy.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M8a.5 and M8a.6 remain In progress pending real R2 capture, fresh RustFS restore and production deployment acceptance.

```
<!-- /evidence-field -->

