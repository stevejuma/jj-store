---
schema: 1
id: E-HISTORY-IMPORT-001
---

# E-HISTORY-IMPORT-001

<!-- evidence-field:id markdown -->
## Id

E-HISTORY-IMPORT-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M18.9
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-COLLAB-018
- JST-UI-016
- JST-GOV-002
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-02
<!-- /evidence-field -->

<!-- evidence-field:revision markdown -->
## Revision

Enclosing Jujutsu change rwqluozr
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- .changeset/local-agent-history-import.md
- Cargo.lock
- catalog/components/store-application/StoreHistoryImport.stories.svelte
- catalog/fixtures/HistoryImportFixture.svelte
- crates/jj-agent/src/normalize.rs
- crates/jj-agent/src/normalizers/history.rs
- crates/jj-agent/src/normalizers/mod.rs
- crates/jj-store-http/src/capture_management/history.rs
- crates/jj-store-http/src/capture_management.rs
- crates/jj-store-http/src/contract/capture_tests.rs
- crates/jj-store-http/src/dto.rs
- crates/jj-store-server/Cargo.toml
- crates/jj-store-server/src/history_import/browse.rs
- crates/jj-store-server/src/history_import/journal.rs
- crates/jj-store-server/src/history_import/preview.rs
- crates/jj-store-server/src/history_import/publication.rs
- crates/jj-store-server/src/history_import/sources.rs
- crates/jj-store-server/src/history_import/tests.rs
- crates/jj-store-server/src/history_import.rs
- crates/jj-store-server/src/lib.rs
- crates/jj-store-server/src/process/reload_capture.rs
- crates/jj-store-server/tests/capture_management/http_admission.rs
- crates/jj-store-service/src/capture_management/history.rs
- crates/jj-store-service/src/capture_management.rs
- crates/jj-store-service/src/collaboration/agent_session_timing.rs
- crates/jj-store-service/src/collaboration/models.rs
- crates/jj-store-service/src/native_agent.rs
- crates/jj-store-service/src/transport.rs
- docs/maintenance/coverage.json
- docs/site/guides/capture.md
- docs/site/reference/api/installation.md
- docs/site/reference/api/types.md
- docs/site/technical/capture.md
- schemas/openapi.json
- spec/src/current/contracts/api/31-local-capture-configuration-editing.md
- spec/src/current/contracts/architecture/12-usable-capture-preview-scope.md
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/contracts/cli/18-m18-automatic-capture-configuration-and-controls-continued-2.md
- spec/src/current/contracts/collaboration/09-explicit-inactive-history-import.md
- spec/src/current/contracts/compatibility/11-installation-operational-settings-contracts.md
- spec/src/current/contracts/documentation/08-interactive-agent-execution.md
- spec/src/current/contracts/mutations/18-m18-shared-capture-service-semantics.md
- spec/src/current/contracts/ui/09-transient-store-settings.md
- spec/src/current/progress/M18/history/M18.9/SUMMARY.nav.md
- spec/src/current/progress/M18/history/M18.9/index.md
- spec/src/current/progress/M18/history/SUMMARY.nav.md
- spec/src/current/progress/M18/history/index.md
- spec/src/current/progress/M18/index.md
- spec/src/history/2026/12/02/SUMMARY.nav.md
- spec/src/history/2026/12/02/index.md
- web/src/lib/api/generated.ts
- web/src/lib/controller/capture-management.svelte.ts
- web/src/lib/controller/capture-types.ts
- web/src/lib/controller/history-import.svelte.ts
- web/src/lib/controller/history-import.ts
- web/src/lib/controller/production-capture-management.ts
- web/src/lib/controller/production-store-lifecycle.svelte.ts
- web/src/lib/controller/production-store-state.svelte.ts
- web/src/lib/ui/store-settings/StoreCaptureSettings.svelte
- web/src/lib/ui/store-settings/StoreHistoryImport.svelte
- web/src/lib/ui/store-settings/StoreHistoryRequests.svelte
- web/src/lib/ui/store-settings/StoreHistoryTranscript.svelte
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-server/src/history_import/tests.rs#independent_history_redacts_publishes_and_recovers_exact_snapshot
- crates/jj-store-server/src/history_import/tests.rs#mixed_repository_and_changed_preview_do_not_publish
- crates/jj-store-server/src/history_import/tests.rs#independent_history_accepts_cursor_and_sqlite_snapshots
- crates/jj-store-http/src/contract/capture_tests.rs#local_history_contract_uses_opaque_actor_free_selectors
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
pnpm dev:disk
pnpm dev:cargo -- check -p jj-store-capture --locked
pnpm dev:clean -- --dry-run
```

**Notes**

The macOS disk guard refused the check with 19.6 GiB free against a 30 GiB floor. Cleanup preview skipped the live original workspace target and found no eligible recovery.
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
pnpm install --frozen-lockfile --ignore-scripts
pnpm view @lapismd/spec-validator version
pnpm exec spec-validator doctor
pnpm spec:search JST-COLLAB-018
cargo update --workspace --offline
```

**Notes**

Installed locked web dependencies and resolved the existing Lapis AI read-only SQLite feature. Doctor passed with the existing customized script-alias warning.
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
node scripts/validation.mjs run validation:rust -- check -j 1 -p jj-store-server --locked
```

**Notes**

The isolated ARM64 Linux worker passed the server check under the repository disk guard.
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
node scripts/validation.mjs run validation:rust -- test -j 1 -p jj-store-server --locked --lib history_import::tests
```

**Notes**

The first run found a malformed fixture string. With the fixture corrected, GNU ld was killed at the worker memory limit. The runner was recovered with Rust's bundled LLD inside its own container.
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
node scripts/validation.mjs run validation:rust -- run -j 1 --quiet --locked -p jj-store-http --example openapi
```

**Notes**

The example completed and emitted the full canonical JSON. Its post-build disk check stopped the CLI-example lane. Cleared reproducible incremental data from this workspace’s idle Docker target before the final fixture run. Validated the captured JSON and generated the schema, TypeScript, and affected HTTP manual pages from it.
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
node scripts/validation.mjs run validation:rust -- test -j 1 -p jj-store-server --locked --lib history_import::tests -- --test-threads=1
```

**Notes**

Three tests passed using the LLD recovery. Fixtures covered all formats, redaction, saved AgentStore details, concurrent deduplication, exact receipt recovery after recreating the history owner, revoked repository binding, mixed repositories, and a changed SQLite snapshot.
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
pnpm exec vitest run --config catalog/vitest.config.ts --project storybook catalog/components/store-application/StoreHistoryImport.stories.svelte
pnpm exec vitest run --config catalog/vitest.config.ts --project catalog-unit web/tests/vite/capture-management.test.ts
```

**Notes**

Three production interaction tests covered keyboard import, exact retry, stale-preview notification and narrow navigation. All 11 existing capture-controller cases passed.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm web:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm catalog:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:contracts
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:architecture
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:ui-ownership
```

**Notes**

Web and catalog type checks reported zero warnings and errors. All eight generated-contract tests and the architecture and ownership checks passed.
<!-- /run -->

<!-- run -->
### Run 9

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown

```

```shell
node scripts/docs.mjs render
pnpm dev:cargo -- fmt --all --check
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:validate
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first
```

**Notes**

Documentation review fingerprints and strict HTML render passed. Checked linked manuals, formatting, canonical scope, milestone updates and fresh evidence coverage.
<!-- /run -->

<!-- run -->
### Run 10

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown

```

```shell
pnpm dev:cargo -- metadata --locked --offline --format-version 1
pnpm dev:cargo -- fmt --all --check
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:contracts
JJ_STORE_VALIDATION_RUNTIME=native pnpm web:check
node scripts/docs.mjs render
```

**Notes**

Rebased onto main at 05e60a957b14 and retained both passkey and history
routes. OpenAPI validated, and the generated TypeScript and HTTP reference
matched the merged schema. Nine contract tests, web types and the strict
manual render passed. The first spec-first run flagged the release-intent
mapping and the distribution chapter now records the minor Changeset.
`pnpm spec:validate`, `pnpm check:progress` and `pnpm spec:first` passed
with the release-intent mapping in place.
<!-- /run -->
<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Cold macOS ARM64 LocalTrusted browser, real RustFS publication, and
  installed-harness acceptance remain open.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

JJ 0.45.1, Git 2.55.0, Rust 1.99.0, pnpm 10.32.1, lapis-ai-capture 0.2.0. macOS ARM64 renderer and isolated Linux Rust worker.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Codex CLI 0.156.1 JSONL, Cursor project JSONL, OpenCode read-only SQLite, LocalTrusted v1 history API, version-1 private history journal and AgentStore history projection.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: Defines independent repository-bound history discovery, verified
  preview, and atomic snapshot import.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: updated
reason: M18.9 tracks independent snapshot acceptance. M18 remains In progress
  with its live capture gates.

```
<!-- /evidence-field -->

