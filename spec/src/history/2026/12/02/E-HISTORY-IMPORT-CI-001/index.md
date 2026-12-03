---
schema: 1
id: E-HISTORY-IMPORT-CI-001
---

# E-HISTORY-IMPORT-CI-001

<!-- evidence-field:id markdown -->
## Id

E-HISTORY-IMPORT-CI-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M18.9
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-COLLAB-018
- JST-UI-016
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-02
<!-- /evidence-field -->

<!-- evidence-field:revision markdown -->
## Revision

Enclosing Jujutsu change lwtwzwrt
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- catalog/components/store-application/StoreHistoryImport.stories.svelte
- crates/jj-store-http/src/contract/tests.rs
- spec/src/current/progress/M18/history/M18.9/SUMMARY.nav.md
- spec/src/current/progress/M18/history/M18.9/index.md
- spec/src/current/progress/M18/history/index.md
- spec/src/history/2026/12/02/E-HISTORY-IMPORT-CI-001/SUMMARY.nav.md
- spec/src/history/2026/12/02/E-HISTORY-IMPORT-CI-001/index.md
- spec/src/history/2026/12/02/SUMMARY.nav.md
- spec/src/history/2026/12/02/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-http/src/contract/tests.rs#contract_inventory_covers_security_methods_media_and_task_bodies
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: fail
failures: 3
hasNote: true
noteEncoding: markdown

```

```shell
gh api --allow-escape-sequences repos/stevejuma/jj-store/actions/jobs/{143833972403,143833974319,143842671928,143835498350}/logs
```

**Notes**

PR run 46984309438 reported three independent failures. Prettier rejected three derived progress pages. Storybook shard 10/12 read focus before the scheduled restoration frame. The Rust inventory still expected 212 paths after five LocalTrusted paths were added. Preflight propagated the formatting failure and nextest canceled the other standard shards after the inventory failed.
<!-- /run -->

<!-- run -->
### Run 2

```yaml
result: fail
failures: 2
hasNote: true
noteEncoding: markdown

```

```shell
pnpm exec prettier --check spec/src/current/progress/M18/history/index.md spec/src/current/progress/M18/history/M18.9/{index.md,SUMMARY.nav.md}
pnpm exec vitest run --config catalog/vitest.config.ts --project storybook catalog/components/store-application/StoreHistoryImport.stories.svelte -t AChangedPreviewCanReloadInANarrowLayout
```

**Notes**

The focused formatter reported three files. In the exact Chromium story, the Sessions button still held focus when the assertion ran.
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
pnpm exec vitest run --config catalog/vitest.config.ts --project storybook catalog/components/store-application/StoreHistoryImport.stories.svelte -t AChangedPreviewCanReloadInANarrowLayout
pnpm exec vitest run --config catalog/vitest.config.ts --project storybook catalog/components/store-application/StoreHistoryImport.stories.svelte
JJ_STORE_VALIDATION_RUNTIME=native pnpm catalog:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:contracts
pnpm exec prettier --check spec/src/current/progress/M18/history/index.md spec/src/current/progress/M18/history/M18.9/{index.md,SUMMARY.nav.md}
pnpm exec prettier --check .
pnpm dev:cargo -- fmt --all --check
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:validate
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first --base 05e60a957b14 --head "$(jj --no-pager log -r @ --no-graph -T commit_id)"
```

**Notes**

The narrow regression and all three history-import stories passed from fresh Vitest launches. The focus assertion still requires the original session button. Catalog types, nine generated-contract checks and formatting passed. Spec validation, progress integrity and the spec-first gate passed after removing the unsupported Storybook name reference from the evidence test list.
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
node scripts/validation.mjs run validation:rust -- test -j 1 -p jj-store-http --locked --lib contract::tests::contract_inventory_covers_security_methods_media_and_task_bodies -- --exact
sh .local/validation/link-low-memory.sh
```

**Notes**

The exact HTTP inventory test passed on the isolated Linux ARM64 Rust worker using the existing container-only linker helper. The five import paths are individually required. The test retains its total, LocalTrusted and other-route count checks.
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

JJ 0.45.1, Rust 1.99.0, pnpm 10.32.1, Playwright 1.65.1. macOS Chromium and isolated Linux ARM64 Rust.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

LocalTrusted v1 OpenAPI inventory, Chromium Storybook interaction and Markdown progress navigation.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

PR #127 test and formatting repair. The full local Rust workspace, full local Storybook suite and artifact release qualification are out of scope for the focused changes.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Verify hosted required checks on the corrected head. M18.9 still requires cold macOS acceptance with installed harnesses and real RustFS.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: The test requires the five existing history routes and waits for the
  existing focus restoration. The shipped API, application behavior and storage
  formats stay as specified.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M18.9 remains In progress. The focused CI repairs do not qualify the
  separate cold installed-harness and real-RustFS gate.

```
<!-- /evidence-field -->

