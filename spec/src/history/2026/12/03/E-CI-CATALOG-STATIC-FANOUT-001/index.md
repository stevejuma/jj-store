---
schema: 1
id: E-CI-CATALOG-STATIC-FANOUT-001
---

# E-CI-CATALOG-STATIC-FANOUT-001

<!-- evidence-field:id markdown -->
## Id

E-CI-CATALOG-STATIC-FANOUT-001
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-03
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M30
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-UI-001
- JST-UI-004
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- .storybook/main.ts
- spec/src/current/contracts/ui/07-application-startup.md
- spec/src/current/governance/09-catalog-validation.md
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
failures: 1
hasNote: true
noteEncoding: markdown

```

```shell
DEBUG=pw:protocol npx --yes --package=node@22.23.5 node --test scripts/catalog-browser.test.mjs
```

**Notes**

Before: 926 JS assets; Chromium reports ERR_INSUFFICIENT_RESOURCES while Docs mounts multiple application iframes; Storybook index fetch produces Failed to fetch. Hosted run 47083198444 fails the same browser-error guard.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm build-storybook; DEBUG=pw:protocol npx --yes --package=node@22.23.5 node --test scripts/catalog-browser.test.mjs
```

**Notes**

Fresh build: 750 JS assets, with named framework, icons and Design Core helper groups. Three fresh-browser exact runs pass with zero resource errors in every protocol log. Storybook discards build from viteConfigPath; grouping must be applied in viteFinal.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm catalog:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm catalog:test
```

**Notes**

Zero errors/warnings; 494 boundary modules and specification-backed parity pass. The complete catalog:test lane also passes 193 files / 1223 tests with one existing skip.
<!-- /run -->
<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Finish repeat cold Node 22 runs, catalog units and final-head full hosted
  catalog interaction/accessibility and static acceptance.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

Node 22.23.5 browser harness; Node 24.15.0 build; frozen Storybook 10.6.9, Vite 8.4.0.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Static Storybook chunk layout only; independent story and production entries retained.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Shared catalog build infrastructure requires catalog check/unit, full source interaction/accessibility and fresh built static browser acceptance. Rust is out of scope. Network and browser-error guards remain unchanged; no visual baselines updated.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Require all final-head hosted checks before merging, then regenerate and qualify release PR 118.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-UI-001 now explicitly requires bounded shared-module fanout for
  concurrent cold Docs canvases; JST-UI-004 retains backend-free deterministic
  fixtures.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress; this catalog build repair does not qualify
  release publication or visual baselines.

```
<!-- /evidence-field -->

