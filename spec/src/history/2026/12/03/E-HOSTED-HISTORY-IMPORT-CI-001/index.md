---
schema: 1
id: E-HOSTED-HISTORY-IMPORT-CI-001
---

# E-HOSTED-HISTORY-IMPORT-CI-001

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-HISTORY-IMPORT-CI-001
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

<!-- evidence-field:date markdown -->
## Date

2026-12-03
<!-- /evidence-field -->

<!-- evidence-field:revision markdown -->
## Revision

Enclosing Jujutsu change koostnwq
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- crates/jj-store-http/src/contract.rs
- crates/jj-store-server/src/history_import/hosted/tests.rs
- crates/jj-store-server/src/history_import/hosted.rs
- docs/maintenance/coverage.json
- docs/site/reference/api/collaboration.md
- schemas/openapi.json
- spec/src/current/contracts/api/31-local-capture-configuration-editing.md
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/contracts/cli/18-m18-automatic-capture-configuration-and-controls-continued-2.md
- spec/src/current/contracts/collaboration/09-explicit-inactive-history-import.md
- spec/src/current/contracts/mutations/18-m18-shared-capture-service-semantics.md
- web/src/lib/api/generated.ts
- spec/src/current/progress/M18/history/M18.10/index.md
- spec/src/history/2026/12/03/index.md
- spec/src/history/2026/12/03/SUMMARY.nav.md
- spec/src/history/2026/12/03/E-HOSTED-HISTORY-IMPORT-CI-001/index.md
- spec/src/history/2026/12/03/E-HOSTED-HISTORY-IMPORT-CI-001/SUMMARY.nav.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

[]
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
gh run view 47228215457 --repo stevejuma/jj-store
gh api --allow-escape-sequences repos/stevejuma/jj-store/actions/jobs/144688324539/logs
pnpm exec prettier --check .
```

**Notes**

Hosted targeted Clippy rejected a plain Mutex in the asynchronous preview owner's Arc slot and an import used only by tests. Formatting flagged five canonical pages, which also failed preflight.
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
pnpm exec vitest run --config .local/validation/hosted-history-webkit.config.ts --project storybook catalog/components/store-application/StoreHostedHistoryImport.stories.svelte
pnpm dev:cargo -- fmt --all --check
pnpm docs:review
pnpm exec prettier --check <changed specification and generated projections>
```

**Notes**

The three cold hosted import stories passed in WebKit 27.2. Initialized the shared preview table with its Arc default and moved the timer import into the test module. Scoped spec formatting and review checks passed. Clarified the hosted conflict, expiry and unknown-outcome descriptions because they differ from signed AgentStore paging. The format correction preserves the previously recorded evidence.
<!-- /run -->
<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Confirm the corrected Rust compile, exact reference generation and native test
  on GitHub.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

Rust 1.99.0, pnpm 10.32.1, Vitest 5.1.2 and Playwright WebKit 27.2.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Hosted v1 history status descriptions, formatted canonical requirements and the preview manager's asynchronous owner.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Hosted validation repair and WebKit interaction evidence.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Rerun hosted checks on the corrected branch. Retain the separate cold hosted RustFS gate.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: Documents the hosted expiry, retry conflict and ambiguous receipt
  outcomes under the existing exact-request policy.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M18.10 remains In progress through native and real-store acceptance.

```
<!-- /evidence-field -->

