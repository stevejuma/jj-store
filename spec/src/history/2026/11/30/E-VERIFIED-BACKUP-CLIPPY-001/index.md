---
schema: 1
id: E-VERIFIED-BACKUP-CLIPPY-001
---

# E-VERIFIED-BACKUP-CLIPPY-001

<!-- evidence-field:id markdown -->
## Id

E-VERIFIED-BACKUP-CLIPPY-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M8a.5
- M8a.6
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-ADAPT-006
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

- crates/jj-store-adapters/tests/backup.rs
- spec/src/current/contracts/adapters/13-verified-native-backup-and-restore.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-adapters/tests/backup.rs#restore_rejects_changed_object_version_before_manifest_publication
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
node scripts/ci-exec.mjs rust-build -- node scripts/ci-build.mjs ordinary
node scripts/ci-exec.mjs targeted-build -- node scripts/ci-build.mjs targeted
```

**Notes**

Hosted PR run `46367322845`, jobs `141676272496` and `141676272439`, both
reported the remaining unused `snapshot` binding in the corruption regression.
The destructure now explicitly discards that value. Local managed Cargo remains
blocked by the unchanged 30 GiB free-space floor, so hosted CI owns compilation.
<!-- /run -->

<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Pass the replacement affected and ordinary hosted Rust build jobs.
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

The corruption regression discards an unused fixture snapshot. This is a
test-only warnings-as-errors repair with no backup, restore, storage, process,
API, CLI, deployment or browser behavior change.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Push the correction and record the exact replacement hosted result separately.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-ADAPT-006 now states the protected warnings-as-errors build gate explicitly; native backup and restore behavior and public formats remain unchanged.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M8a.5 and M8a.6 remain In progress pending hosted compilation, real R2 transfer, offline RustFS restore and production acceptance.

```
<!-- /evidence-field -->
