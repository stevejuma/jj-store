---
schema: 1
id: E-VERIFIED-BACKUP-001
---

# E-VERIFIED-BACKUP-001

<!-- evidence-field:id markdown -->
## Id

E-VERIFIED-BACKUP-001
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

- .changeset/verified-r2-restore.md
- Cargo.lock
- crates/jj-store-adapters/Cargo.toml
- crates/jj-store-adapters/src/backup.rs
- crates/jj-store-adapters/src/lib.rs
- crates/jj-store-adapters/tests/backup.rs
- crates/jj-store-cli/help/server-config.md
- crates/jj-store-cli/src/server_commands.rs
- crates/jj-store-cli/src/server_process.rs
- crates/jj-store-cli/tests/server_executable.rs
- crates/jj-store-http/src/contract/tests.rs
- crates/jj-store-http/src/dto.rs
- crates/jj-store-http/src/lib.rs
- crates/jj-store-server/src/backup.rs
- crates/jj-store-server/src/config/format-2-example.toml
- crates/jj-store-server/src/config/types.rs
- crates/jj-store-server/src/config.rs
- crates/jj-store-server/src/lib.rs
- crates/jj-store-server/src/process/backup.rs
- crates/jj-store-server/src/process/preparation.rs
- crates/jj-store-server/src/process/running.rs
- crates/jj-store-server/src/process.rs
- crates/jj-store-server/src/storage.rs
- crates/jj-store-service/src/backup.rs
- crates/jj-store-service/src/lib.rs
- deploy/coolify/README.md
- deploy/coolify/docker-compose.yml
- docs/maintenance/coverage.json
- docs/site/cli/jj-store.md
- docs/site/getting-started/hosted.md
- docs/site/reference/api/types.md
- docs/site/reference/configuration.md
- docs/site/reference/environment.md
- schemas/openapi.json
- spec/src/current/contracts/adapters/13-verified-native-backup-and-restore.md
- spec/src/current/contracts/adapters/SUMMARY.nav.md
- spec/src/current/contracts/adapters/index.md
- spec/src/current/contracts/api/04-requirements.md
- spec/src/current/contracts/api/05-bootstrap-and-browser-admission.md
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/contracts/architecture/33-hosted-rustfs-image.md
- spec/src/current/contracts/cli/03-requirements.md
- spec/src/current/contracts/cli/41-verified-backup-restore.md
- spec/src/current/contracts/cli/SUMMARY.nav.md
- spec/src/current/contracts/cli/index.md
- spec/src/current/contracts/compatibility/02-requirements.md
- spec/src/current/contracts/documentation/14-hosted-deployment.md
- spec/src/current/contracts/mutations/05-typed-native-command-preparation.md
- spec/src/current/progress/M8a/index.md
- spec/src/history/2026/11/30/E-VERIFIED-BACKUP-001/SUMMARY.nav.md
- spec/src/history/2026/11/30/E-VERIFIED-BACKUP-001/index.md
- spec/src/history/2026/11/30/SUMMARY.nav.md
- spec/src/history/2026/11/30/index.md
- spec/src/history/2026/11/SUMMARY.nav.md
- spec/src/history/2026/11/index.md
- web/src/lib/api/generated.ts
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
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
pnpm dev:cargo -- test -p jj-store-adapters --test backup
```

**Notes**

The repository safety wrapper stopped before Cargo because the host had 24.0
GiB free against the unchanged 30.0 GiB floor. The active target is owned by
the live macOS Virtualization process (PID 7523), and
`pnpm dev:clean -- --dry-run` found no eligible safe cleanup. Local Rust
compilation and test execution remain deliberately blocked; hosted CI is the
qualification path.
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
cargo fmt --package jj-store-adapters -- --check
cargo metadata --no-deps --format-version 1
```

**Notes**

The initial adapter formatting check passed and Cargo resolved the changed
workspace manifests without building. Later targeted `cargo fmt` runs covered
all five affected Rust packages after the CLI, HTTP and process tests were
added.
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
pnpm exec spec-validator doctor --json
pnpm spec:search "JST-ADAPT-006"
pnpm spec:search "verified native backup restore" --semantic
```

**Notes**

Doctor passed with only the repository's known script-alias warning. QMD exact
and semantic discovery selected the owning adapter, CLI, API and M8a chapters
before implementation.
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
pnpm exec prettier --write deploy/coolify/docker-compose.yml deploy/coolify/README.md docs/site/getting-started/hosted.md docs/site/reference/environment.md docs/site/reference/configuration.md crates/jj-store-cli/help/server-config.md .changeset/verified-r2-restore.md schemas/openapi.json web/src/lib/api/generated.ts docs/site/cli/jj-store.md docs/site/reference/api/types.md
cargo fmt --package jj-store-adapters --package jj-store-service --package jj-store-server --package jj-store-http --package jj-store
```

**Notes**

Targeted source, deployment, generated-contract and documentation formatting
completed without touching unrelated packages.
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
pnpm docs:check
```

**Notes**

The 145-file documentation closure built successfully with nine Mermaid
diagrams and all links and anchors valid in clean run
`jj-store-validation-ed7ceebf-5d2c-4b64-9309-6a50532ac493`.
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
jj --no-pager diff --name-only | rg '\.(json|md|ts|yml)$' | xargs pnpm exec prettier --check
cargo fmt --package jj-store-adapters --package jj-store-service --package jj-store-server --package jj-store-http --package jj-store -- --check
```

**Notes**

All changed Prettier-supported files and the five affected Rust packages pass
their final formatting checks.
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
pnpm check:progress
pnpm spec:validate
pnpm spec:first
```

**Notes**

Progress validates 190 tasks and 1,103 evidence records, all eight
specification validators pass across 4,792 chapters and 213 requirements, and
spec-first accepts 35 protected files across ten canonical chapters.
<!-- /run -->

<!-- run -->
### Run 8

```yaml
result: fail
failures: 2
hasNote: true
noteEncoding: markdown
```

```shell
node scripts/ci-exec.mjs rust-build -- node scripts/ci-build.mjs ordinary
```

**Notes**

Hosted PR run `46366052128`, job `141672794656`, compiled the changed adapter
test far enough for Rust 1.99 Clippy to report two denied warnings: an unused
fixture parameter and a manually implemented derivable `Default`. Production
backup code compiled through this boundary; the correction removes the unused
parameter and derives the identical fixture default.
<!-- /run -->

<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Compile and run the focused adapter, server, CLI and HTTP regressions in protected hosted CI.
- Qualify a real private Cloudflare R2 transfer and fresh embedded-RustFS offline restore.
- Complete Coolify production acceptance without exposing R2 or making it primary storage.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

Rust/Cargo 1.99.0, Node 26.13.1, workspace pnpm 10.32.1,
`@lapismd/spec-validator` 0.2.1 and Wrangler 4.169.0. The hosted CI and R2
provider versions will be appended when those gates complete.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Adds immutable backup inventory, certificate and `latest-verified` JSON format
1 under a target-identity namespace. Adds `interval_seconds` to format-2 backup
configuration with a backward-compatible 3600-second default. Adds `heads` to
the generated HTTP restore-point schema while retaining singular `operation`
as a compatibility summary.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

RustFS remains authoritative primary storage. A process-owned read-authorized
worker immediately and periodically copies every registered repository's full
manifest-selected native closure to a private S3/R2 target, verifies immutable
inventories and certificates, then CAS-advances the selected restore point.
Offline restore verifies recorded versions, lengths and digests, installs the
manifest last and reopens the complete closure through the service boundary.
Hosted credentials remain an in-memory environment overlay; browsers receive
bounded live status only.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Push the reviewable change for hosted compilation, repair any exact failures,
then run real R2 backup/restore and Coolify acceptance before advancing M8a.5 or
M8a.6 to Done.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-ADAPT-006 now defines immutable verified restore points and offline
  recovery; JST-CLI-005 adds the bounded schedule, hosted overlay and restore
  command; JST-API-007 exposes live credential-free status. The owning adapter,
  CLI, API and bootstrap chapters changed with the implementation.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: updated
reason: M8a.5 and M8a.6 move from Deferred to In progress. Implementation and
  fake-store regressions are present, but protected compilation, real R2
  transfer, fresh RustFS restore and production acceptance still gate Done.

```
<!-- /evidence-field -->

