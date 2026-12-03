---
schema: 1
id: E-CI-BROWSER-INVENTORY-001
---

# E-CI-BROWSER-INVENTORY-001

<!-- evidence-field:id markdown -->
## Id

E-CI-BROWSER-INVENTORY-001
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
- spec/src/current/contracts/api/16-browsing-ui-execution.md
- spec/src/current/governance/12-git-bridge-governance.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/web-manifest.test.mjs#browser manifest generation enforces server count and byte limits
- scripts/view-module-urls.test.mjs#built retry URLs use emitted entries and resolve relative to their importing chunk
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
pnpm exec vite build --config web/vite.config.ts && node scripts/web-manifest.mjs
```

**Notes**

PR #122 candidate produced 257 assets including five agent icons, exceeding the existing 256-file bound; 11547 bytes.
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
pnpm exec vite build --config web/vite.config.ts && node scripts/web-manifest.mjs
```

**Notes**

Cold build with repository-owned Community presentation grouped: all 189 reachable assets and icons retained, 8765 bytes. No server bound raised.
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
node --test scripts/web-manifest.test.mjs scripts/view-module-urls.test.mjs
```

**Notes**

9 tests passed, including bounded inventory rejection and compiler-owned lazy retry URLs.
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

Vite 8.4.0; PR #122 npm cohort; native Node 26.13.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Manifest v1, 256-file and 16384-byte bounds unchanged.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Production bundler partitioning; all application modules, fonts, styles and lazy retries remain reachable.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Require complete hosted application, Help and catalog acceptance on the final candidate before merge.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: JST-ARCH-005 and JST-API-001 retain released dependencies, portable
  artifacts, exact lazy entries, browser authority and asset security bounds.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress; this build repair does not qualify publication
  or other platforms.

```
<!-- /evidence-field -->

