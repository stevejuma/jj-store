---
schema: 1
id: E-CI-CAPTURE-RECEIPT-STORY-001
---

# E-CI-CAPTURE-RECEIPT-STORY-001

<!-- evidence-field:id markdown -->
## Id

E-CI-CAPTURE-RECEIPT-STORY-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M30
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-API-001
- JST-UI-016
- JST-GOV-003
- JST-GOV-004
- JST-GOV-011
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-03
<!-- /evidence-field -->

<!-- evidence-field:revision markdown -->
## Revision

Enclosing Jujutsu change powltrkn
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Correct the single hosted Storybook receipt-recovery race from PR #128 run
47002212730. The story now waits for and invokes the retained Imports-tab
`Refresh import status` control after an unknown import response, instead of
requiring the transient unknown-outcome action to remain mounted while automatic
receipt observation completes. Production capture state, fixtures, commands,
request identity, schemas and test inventory are unchanged. Validation covers
the exact story, all 23 stories in its file and the catalog type/boundary lane;
unrelated browser, Rust and release suites remain outside this follow-up.
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- catalog/components/store-application/StoreCaptureSettings.stories.svelte
- spec/src/current/contracts/ui/27-usable-capture-settings-lifecycle.md
- spec/src/history/2026/12/03/E-CI-CAPTURE-RECEIPT-STORY-001/index.md
- spec/src/history/2026/12/03/E-CI-CAPTURE-RECEIPT-STORY-001/SUMMARY.nav.md
- spec/src/history/2026/12/03/index.md
- spec/src/history/2026/12/03/SUMMARY.nav.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- web/tests/browser/local-capture-settings.spec.ts#cold capture controls preserve
  intent and snapshot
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
gh run view 47002212730 --repo stevejuma/jj-store --json status,conclusion,headSha,jobs,url,updatedAt
gh api --allow-escape-sequences /repos/stevejuma/jj-store/actions/jobs/143897815943/logs
```

**Notes**

Exact pushed head `62dc270ee2e6478c91c764d89a94eecda38b8ef1` had 106 passing Storybook tests and one failure in `UnknownImportReceiptInspection`. The DOM already showed completed import progress and the retained `Refresh import status` control, while the transient `Check original import receipt` action had been removed by automatic recovery.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook -- catalog/components/store-application/StoreCaptureSettings.stories.svelte -t UnknownImportReceiptInspection
```

**Notes**

The first cold local attempt collected no tests because Vite discovered and optimized `@lucide/svelte/icons/folder-open`, forced a reload and could not retain the browser setup import. This was a local prerequisite/cache failure, not the hosted assertion.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook -- catalog/components/store-application/StoreCaptureSettings.stories.svelte -t UnknownImportReceiptInspection
```

**Notes**

Before correction, the stabilized exact target passed once with one test and 22 skipped. This confirms timing dependence and does not negate the hosted failure.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook -- catalog/components/store-application/StoreCaptureSettings.stories.svelte -t UnknownImportReceiptInspection --repeats=4
```

**Notes**

After correction, the exact story and four Vitest repeats passed. The story waits for the stable Imports-tab refresh control, retains the original request and still proves completed boundary presentation after explicit inspection.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook -- catalog/components/store-application/StoreCaptureSettings.stories.svelte
```

**Notes**

All 23 stories in the directly affected capture settings file passed in 14.60 seconds.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm catalog:check
pnpm exec prettier --check catalog/components/store-application/StoreCaptureSettings.stories.svelte
```

**Notes**

Catalog Svelte diagnostics reported zero errors and zero warnings, 494 module boundaries passed, Storybook parity passed its specification validator, and the changed story remained formatted.
<!-- /run -->

<!-- run -->
### Run 7

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
CI=true JJ_STORE_CI_PREBUILT=1 pnpm exec playwright test --config web/playwright.config.ts local-capture-settings.spec.ts --grep 'cold capture controls preserve intent and snapshot'
```

**Notes**

The existing canonical browser case could not start because this checkout has no prebuilt `target/debug/examples/browser_preview`. Building that unchanged Rust-backed application surface is outside this Storybook-only repair and remains covered by fresh hosted CI. No browser test was collected.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first -- --base 62dc270ee2e6478c91c764d89a94eecda38b8ef1 --head 092bd087dd2d8b8efe14b140480338da8a9d3fd0
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:validate
pnpm exec prettier --check catalog/components/store-application/StoreCaptureSettings.stories.svelte spec/src/current/contracts/ui/27-usable-capture-settings-lifecycle.md spec/src/history/2026/12/03/E-CI-CAPTURE-RECEIPT-STORY-001/index.md spec/src/history/2026/12/03/E-CI-CAPTURE-RECEIPT-STORY-001/SUMMARY.nav.md spec/src/history/2026/12/03/index.md spec/src/history/2026/12/03/SUMMARY.nav.md
```

**Notes**

Exact parent-to-working-copy spec-first passed for one protected story and one canonical UI chapter. Progress passed with 191 tasks and 1,124 evidence records; all eight specification validators passed across 4,842 chapters and 213 requirements; all changed files remained formatted.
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

Local Node v26.13.1, pnpm 10.32.1 and Vitest 5.1.2 on macOS ARM64; hosted failure used PR #128 run 47002212730.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No production API, stored format, schema, fixture, test count or command change.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Commit and push the correction, then follow the replacement exact-head CI through protected auto-merge.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: JST-UI-016 and JST-API-001 already require retained exact recovery actions
  and the import-status inspection control to remain valid when background recovery
  has removed the transient unknown action. The Storybook interaction now exercises
  that specified control; production capture behavior, request identity, retry and
  receipt semantics are unchanged.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress. This repair qualifies one blocking Storybook
  interaction only; fresh protected exact-head CI is still required and the
  milestone's remaining distribution gates are unchanged.
```
<!-- /evidence-field -->
