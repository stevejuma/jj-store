---
schema: 1
id: E-DEPENDENCY-AUTOMATION-012
---

# E-DEPENDENCY-AUTOMATION-012

<!-- evidence-field:id markdown -->
## Id

E-DEPENDENCY-AUTOMATION-012
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M30
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-UI-001
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-11-28
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- catalog/components/store-application/StoreSearchSettings.stories.svelte
- spec/src/history/2026/11/28/E-DEPENDENCY-AUTOMATION-012/index.md
- spec/src/history/2026/11/28/E-DEPENDENCY-AUTOMATION-012/SUMMARY.nav.md
- spec/src/history/2026/11/28/SUMMARY.nav.md
- spec/src/history/2026/11/28/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/catalog-browser.test.mjs#cold_catalog_contract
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
GitHub PR checks 46202224587 jobs 141156890286 and 141157282522
```

**Notes**

The source Storybook shard passed 106/107 cases and exposed one stale story
locator: the Index budget selector visibly and accessibly started at `MiB`, but
the story expected `bytes`. The static-catalog job independently reached its
final page-error assertion with one `Failed to fetch` rejection and no
unexpected external, WebSocket or `/v1` request.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook catalog/components/store-application/StoreSearchSettings.stories.svelte
```

**Notes**

The corrected exact visible-name locator passed with all 9/9 interaction and
accessibility cases in the owning story file. The product control and its Axe
4.14-visible accessible name were not changed.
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
pnpm catalog:test:browser
node --test scripts/catalog-browser.test.mjs  # five consecutive collected-bundle reruns
```

**Notes**

The exact cold built-catalog lane passed 1/1 after a fresh Storybook build. Five
additional consecutive executions against that collected bundle passed 5/5.
The hosted `Failed to fetch` could not be reproduced and remains a one-off
navigation or runner-network cancellation, not a waived assertion or retained
product failure.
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

Svelte 5.57.3; Axe 4.14.0; Playwright and Chromium 1.65.1; Vitest 5.1.1;
Storybook 10.6.8.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No authoritative, portable or persisted product format changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Correct the governed Storybook interaction to select the Index budget unit by
its actual visible initial `MiB` value while retaining the accepted Axe 4.14
accessible-name contract and strict cold-catalog error gate.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Require complete green hosted checks on the repaired pull-request head.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: JST-UI-001 already requires blocking interaction and accessibility
  checks. The story now names the control's existing visible MiB state; product
  behavior, accessible naming, commands and canonical values are unchanged.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress; this exact story repair and repeated cold
  catalog pass do not close hosted, image, platform or release qualification.
```
<!-- /evidence-field -->
