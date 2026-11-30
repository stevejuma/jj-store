---
schema: 1
id: E-VERIFIED-BACKUP-CLIPPY-002
---

# E-VERIFIED-BACKUP-CLIPPY-002

<!-- evidence-field:id markdown -->
## Id

E-VERIFIED-BACKUP-CLIPPY-002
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

- crates/jj-store-http/src/dto.rs
- crates/jj-store-http/src/lib.rs
- spec/src/current/contracts/api/05-bootstrap-and-browser-admission.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-http/src/dto.rs#bootstrap_snapshots_the_current_backup_worker_status
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: fail
failures: 2
hasNote: true
noteEncoding: markdown
```

```shell
node scripts/ci-exec.mjs rust-build -- node scripts/ci-build.mjs ordinary
node scripts/ci-exec.mjs targeted-build -- node scripts/ci-build.mjs targeted
```

**Notes**

Hosted PR run `46368705457`, jobs `141680471016` and `141680471054`, rejected
`BackupStatuses::len` without `is_empty` and a test-only field reassignment after
`Config::default`. The collection now exposes the matching emptiness query, the
bootstrap regression exercises it, and the fixture uses one struct initializer.
<!-- /run -->

<!-- run -->
### Run 2

```yaml
result: pass
failures: 0
```

```shell
pnpm format:rust:check
```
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
pnpm dev:cargo -- test -p jj-store-http bootstrap_snapshots_the_current_backup_worker_status --locked
```

**Notes**

The managed build preflight preserved live PID `7523` and refused compilation
with 23.0 GiB free against the repository's 30.0 GiB minimum. A dry-run cleanup
found no idle eligible target to reclaim. Replacement hosted CI therefore owns
the exact compile, Clippy and regression result.
<!-- /run -->

<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Pass replacement affected and ordinary hosted Rust build jobs.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

jj-store 0.2.0; Rust/Cargo 1.99.0.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Backup inventories, certificates, restore points, API and configuration formats
are unchanged.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

This warnings-as-errors repair adds the conventional read-only `is_empty`
companion to the status collection, documents its consistency with length and
snapshot, and changes only test construction style. Backup, restore, storage,
process, API payload, CLI, deployment and browser behavior remain unchanged.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Push the correction and record the exact replacement hosted result separately.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: The Rust status collection and owning API chapter now state the conventional read-only is_empty companion required by warnings-as-errors; every serialized contract remains unchanged.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M8a.5 and M8a.6 remain In progress pending hosted compilation, real R2 transfer, offline RustFS restore and production acceptance.

```
<!-- /evidence-field -->
