---
schema: 1
id: E-HOSTED-HISTORY-IMPORT-001
---

# E-HOSTED-HISTORY-IMPORT-001

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-HISTORY-IMPORT-001
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-03
<!-- /evidence-field -->

<!-- evidence-field:revision markdown -->
## Revision

Enclosing Jujutsu change wzzkkpnz
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M18.10
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-COLLAB-018
- JST-API-001
- JST-UI-016
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- .changeset/hosted-agent-history-import.md
- Cargo.lock
- catalog/components/store-application/StoreHostedHistoryImport.stories.svelte
- catalog/fixtures/HostedHistoryImportFixture.svelte
- crates/jj-store-cli/Cargo.toml
- crates/jj-store-cli/src/agent_commands/history.rs
- crates/jj-store-cli/src/agent_commands/types.rs
- crates/jj-store-cli/src/agent_commands.rs
- crates/jj-store-http/src/contract/tests.rs
- crates/jj-store-http/src/contract.rs
- crates/jj-store-http/src/hosted_history.rs
- crates/jj-store-http/src/lib.rs
- crates/jj-store-server/Cargo.toml
- crates/jj-store-server/src/history_import/hosted/receipts.rs
- crates/jj-store-server/src/history_import/hosted/tests.rs
- crates/jj-store-server/src/history_import/hosted.rs
- crates/jj-store-server/src/history_import/preview.rs
- crates/jj-store-server/src/history_import/publication.rs
- crates/jj-store-server/src/history_import.rs
- crates/jj-store-server/src/process/preparation.rs
- crates/jj-store-service/src/capture_management/history.rs
- docs/maintenance/coverage.json
- docs/site/cli/jj-agent.md
- docs/site/guides/capture.md
- docs/site/reference/api/collaboration.md
- docs/site/reference/api/types.md
- schemas/openapi.json
- spec/src/current/contracts/api/31-local-capture-configuration-editing.md
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/contracts/cli/18-m18-automatic-capture-configuration-and-controls-continued-2.md
- spec/src/current/contracts/collaboration/09-explicit-inactive-history-import.md
- spec/src/current/contracts/compatibility/11-installation-operational-settings-contracts.md
- spec/src/current/contracts/documentation/08-interactive-agent-execution.md
- spec/src/current/contracts/mutations/18-m18-shared-capture-service-semantics.md
- spec/src/current/contracts/ui/09-transient-store-settings.md
- spec/src/current/progress/M18/history/M18.10/SUMMARY.nav.md
- spec/src/current/progress/M18/history/M18.10/index.md
- spec/src/current/progress/M18/history/SUMMARY.nav.md
- spec/src/current/progress/M18/history/index.md
- spec/src/current/progress/M18/index.md
- spec/src/history/2026/12/03/E-HOSTED-HISTORY-IMPORT-001/SUMMARY.nav.md
- spec/src/history/2026/12/03/E-HOSTED-HISTORY-IMPORT-001/index.md
- spec/src/history/2026/12/03/SUMMARY.nav.md
- spec/src/history/2026/12/03/index.md
- web/src/lib/api/generated.ts
- web/src/lib/controller/contracts.ts
- web/src/lib/controller/hosted-history.ts
- web/src/lib/controller/http-store-data-source.ts
- web/src/lib/controller/native-data-source.ts
- web/src/lib/controller/production-store-view.ts
- web/src/lib/ui/store-collaboration/StoreAgentSessions.svelte
- web/src/lib/ui/store-collaboration/StoreHostedHistoryImport.svelte
- web/src/lib/ui/store-collaboration/StoreHostedHistoryPicker.svelte
- web/src/lib/ui/store-settings/StoreHistoryTranscript.svelte
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-http/src/contract/tests.rs#contract_inventory_covers_security_methods_media_and_task_bodies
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
pnpm dev:cargo -- check -p jj-store-server -p jj-store --locked
```

**Notes**

The managed Cargo preflight stopped before compilation. Free space was 2.1 GiB before cleanup and 2.7 GiB afterward, against a 30 GiB floor. The build-target cleanup preview had no candidates. Local Docker did not respond and the configured SSH Docker context timed out.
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
pnpm exec vitest run --config catalog/vitest.config.ts --project storybook catalog/components/store-application/StoreHostedHistoryImport.stories.svelte catalog/components/store-application/StoreHistoryImport.stories.svelte
```

**Notes**

Six cold Chromium stories passed. Hosted coverage verifies one selected folder file, exact retry and failure toasts for unsupported files, oversized files, rejected previews and expired selections. The three existing LocalTrusted stories passed. Initial runs exposed a fixture matcher and a toast transition race.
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
pnpm dev:cargo -- metadata --locked --offline --format-version 1
pnpm dev:cargo -- fmt --all --check
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:contracts
pnpm exec svelte-check --workspace web --tsconfig tsconfig.json
pnpm exec svelte-check --workspace catalog --tsconfig tsconfig.json
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:architecture
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:ui-ownership
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:validate
pnpm docs:review
node scripts/docs.mjs render
```

**Notes**

Locked dependency resolution, formatting, nine schema/TypeScript contract checks, web and catalog types, ownership and architecture checks passed. Reviewed manual sources and rendered the strict 146-file Help closure. The checked-in OpenAPI and CLI manual projections were assembled from current DTOs and parser definitions. Exact Rust generator comparison still requires native execution.
<!-- /run -->
<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Run the new Rust hosted-import fixture, exact Rust contract generators and CLI
  compile on an eligible runner.
- Qualify the independent client, authenticated hosted browser including WebKit,
  real RustFS restart and exact receipt recovery.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

One selected Codex CLI JSONL, Cursor JSONL or portable single OpenCode session. The hosted endpoints reuse native AgentStore publication. The root aggregate local build and test lanes are out of scope for focused verification.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

jj-store 0.3.0 baseline, JJ 0.45 series, Rust 1.99.0, Node 24.15.0, pnpm 10.32.1 and Playwright 1.65.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Authenticated v1 history import API, imported AgentStore snapshots and jj-store-opencode-session-v1 JSONL.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Verify exact compiled generators and the hosted fixture after pushing the branch. Keep M18.10 open for the cold native acceptance gate.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: Adds current repository Write admission for a caller-selected uploaded
  transcript, bounded redaction preview, exact accepted intent and published
  snapshot receipt.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: updated
reason: M18.10 records local fixture and client checks separately from cold
  hosted RustFS acceptance.

```
<!-- /evidence-field -->

