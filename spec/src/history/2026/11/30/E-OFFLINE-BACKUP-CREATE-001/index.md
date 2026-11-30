---
schema: 1
id: E-OFFLINE-BACKUP-CREATE-001
---

# E-OFFLINE-BACKUP-CREATE-001

<!-- evidence-field:id markdown -->
## Id

E-OFFLINE-BACKUP-CREATE-001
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

implementation
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- crates/jj-store-server/src/backup.rs
- crates/jj-store-cli/src/server_commands.rs
- crates/jj-store-cli/tests/server_executable.rs
- crates/jj-store-cli/help/server-commands.md
- docs/maintenance/coverage.json
- docs/site/cli/jj-store.md
- docs/site/getting-started/hosted.md
- spec/src/current/contracts/adapters/13-verified-native-backup-and-restore.md
- spec/src/current/contracts/cli/41-verified-backup-restore.md
- spec/src/current/contracts/documentation/14-hosted-deployment.md
- spec/src/current/progress/M8a/history/M8a.5/index.md
- spec/src/current/progress/M8a/history/M8a.6/index.md
- spec/src/current/progress/M8a/index.md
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
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
pnpm dev:cargo -- test -p jj-store-cli --test server_executable offline_backup_create_is_excluded_by_the_installation_lock --locked
```

**Notes**

The managed disk preflight preserved live PID `7523` and refused a new Rust
compilation with 23 GiB free against the repository's 30 GiB floor. No idle
eligible build target was available for safe cleanup. Hosted CI must therefore
own compilation and the exact regression result for this slice.
<!-- /run -->

<!-- run -->
### Run 2

```yaml
result: pass
failures: 0
```

```shell
pnpm docs:check
```
<!-- /run -->

<!-- run -->
### Run 3

```yaml
result: fail
failures: 4
hasNote: true
noteEncoding: markdown
```

```shell
pnpm check:progress
```

**Notes**

The first evidence-coverage pass rejected the changed coverage ledger and three
M8a progress pages because they were not yet named in this record. The Files
field now includes every governed page changed by the slice.
<!-- /run -->

<!-- run -->
### Run 4

```yaml
result: pass
failures: 0
```

```shell
pnpm check:progress
```
<!-- /run -->

<!-- run -->
### Run 5

```yaml
result: pass
failures: 0
```

```shell
pnpm spec:validate
```
<!-- /run -->

<!-- run -->
### Run 6

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
pnpm spec:first
```

**Notes**

The spec-first gate required the hosted migration guide to update its owning
JST-DOC-002 canonical chapter. The deployment chapter now governs the retained
legacy volume, separate RustFS destination, environment-only secrets and
rollback boundary.
<!-- /run -->

<!-- run -->
### Run 7

```yaml
result: pass
failures: 0
```

```shell
pnpm spec:first
```
<!-- /run -->

<!-- run -->
### Run 8

```yaml
result: pass
failures: 0
```

```shell
pnpm format:check
```
<!-- /run -->

<!-- run -->
### Run 9

```yaml
result: fail
failures: 3
hasNote: true
noteEncoding: markdown
```

```shell
pnpm check:progress
```

**Notes**

After rebasing onto merged PR #119, the coverage-ledger reason required one
manual conflict resolution because the hosted qualification and offline capture
had reviewed the same HTTP source fingerprint. The first progress replay ran
while that resolution still lived in a temporary child change, so it correctly
reported that the protected coverage change lacked same-change ledger and
evidence coverage. The combined reason and unchanged fingerprint are now folded
into this implementation change with both immutable evidence records retained.
<!-- /run -->

<!-- run -->
### Run 10

```yaml
result: fail
failures: 6
hasNote: true
noteEncoding: markdown
```

```shell
pnpm format:check
```

**Notes**

The rebased documentation closure, progress, specification validation and
spec-first gates passed. Current-main Prettier then required canonical wrapping
in the hosted guide, three owning contract chapters and the two M8a evidence
history pages. The repository formatter has rewritten only those six Markdown
files; no behavior or contract statement changed.
<!-- /run -->

<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Pass hosted compilation and the exact lock-exclusion regression.
- Exercise the command against the stopped legacy R2-primary production volume.
- Restore the verified point into a fresh RustFS-primary volume and complete deployment acceptance.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

jj-store 0.2.0; Rust/Cargo 1.99.0.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

The command emits versioned JSON containing repository, epoch, WAL position,
complete heads, manifest digest, immutable certificate key, object and byte
counts, and whether `latest-verified` advanced. Existing authority, inventory,
certificate and restore-point formats are unchanged.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Adds `jj-store backup create --config PATH --target NAME --repo-id ID` as a
one-shot offline administrative capture. It supports the legacy external-S3/R2
primary, acquires the installation lock, opens one read-only native repository
session, writes and reads back one immutable verified point, shuts storage down
and exits without starting HTTP or changing source authority. The explicit
repository and configured target bound the operation; filesystem-only storage
is rejected and credentials remain process-only.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Commit this slice separately, rebase it onto merged backup support, obtain green
hosted Rust evidence, then use its released multi-architecture image for the
non-destructive production migration.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-ADAPT-006 and JST-CLI-005 now admit a bounded offline verified capture for deliberate external-S3/R2-primary migration without extending serving authority or accepting arbitrary destinations.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M8a.5 and M8a.6 remain In progress pending hosted regression evidence, real R2 capture, fresh RustFS restore and production acceptance.

```
<!-- /evidence-field -->
