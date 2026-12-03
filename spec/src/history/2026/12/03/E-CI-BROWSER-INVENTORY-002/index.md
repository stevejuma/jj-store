---
schema: 1
id: E-CI-BROWSER-INVENTORY-002
---

# E-CI-BROWSER-INVENTORY-002

<!-- evidence-field:id markdown -->
## Id

E-CI-BROWSER-INVENTORY-002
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

- JST-ARCH-005
- JST-API-001
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- web/vite.config.ts
- spec/src/current/governance/12-git-bridge-governance.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/view-loading-assets.test.mjs#built browser defers page views and
  admits their complete dynamic asset closure
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown

```

```shell
pnpm exec vite build --config web/vite.config.ts && node scripts/web-manifest.mjs
```

**Notes**

Narrowed the shared group to avatar, member and chip primitives. Final current-main candidate retains 252 assets, 11353 manifest bytes, complete fonts/styles and independently emitted lazy pages.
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
node --test scripts/web-manifest.test.mjs scripts/view-module-urls.test.mjs scripts/view-loading-assets.test.mjs
```

**Notes**

10 tests pass, including complete built dynamic asset closure and page entries outside the shell import closure.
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

Node 24.15.0 build; Vite 8.4.0 frozen PR #122 graph.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Manifest v1 and the existing 256-file/16384-byte admission limits.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Final chunk granularity review for the same browser inventory regression. E-CI-BROWSER-INVENTORY-001 retains the initial broad-group experiment; this final candidate only groups reusable primitives.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Require the final-head hosted browser and required checks before merge.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: JST-ARCH-005/JST-API-001 retain complete bounded browser delivery and
  independently emitted on-demand page entries.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress; packaging acceptance does not qualify
  publication or other release gates.

```
<!-- /evidence-field -->

