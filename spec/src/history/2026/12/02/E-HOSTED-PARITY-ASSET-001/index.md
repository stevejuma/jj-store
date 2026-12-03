---
schema: 1
id: E-HOSTED-PARITY-ASSET-001
---

# E-HOSTED-PARITY-ASSET-001

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-PARITY-ASSET-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M27
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-UI-005
- JST-API-001
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-02
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- web/vite.config.ts
- spec/src/current/progress/M27/index.md
- spec/src/history/2026/12/02/E-HOSTED-PARITY-ASSET-001/index.md
- spec/src/history/2026/12/02/E-HOSTED-PARITY-ASSET-001/SUMMARY.nav.md
- spec/src/history/2026/12/02/index.md
- spec/src/history/2026/12/02/SUMMARY.nav.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/web-manifest.test.mjs#browser manifest generation enforces server count and byte limits
- scripts/view-loading-assets.test.mjs#built browser defers page views and admits their complete dynamic asset closure
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: fail
failures: 1
```

```shell
gh api --allow-escape-sequences /repos/stevejuma/jj-store/actions/jobs/143866230624/logs
pnpm web:build
```

**Notes**

Exact PR head `278548cd` and the local cold build both reached 257 admitted
assets: 252 application files plus five reviewed agent icons. The unchanged
256-entry server inventory rejected the bundle before browser acceptance.
<!-- /run -->

<!-- run -->
### Run 2

```yaml
result: pass
failures: 0
```

```shell
pnpm client:build
pnpm exec vite build --config web/vite.config.ts
node scripts/web-manifest.mjs
```

**Notes**

The hosted agent-administration types now share the already-mounted
application-environment group. The cold production closure contains 251
application files plus the same five icons: 256 entries and an 11,520-byte
manifest. Every separately emitted application view remains lazy.
<!-- /run -->

<!-- run -->
### Run 3

```yaml
result: pass
failures: 0
```

```shell
node --test scripts/web-manifest.test.mjs scripts/view-loading-assets.test.mjs
```

**Notes**

All five focused manifest and complete dynamic-closure checks passed. The
native count, manifest, per-file and total bundle bounds remain unchanged.
<!-- /run -->

<!-- run -->
### Run 4

```yaml
result: fail
failures: 2
```

```shell
pnpm spec:validate
pnpm spec:first
```

**Notes**

The first validation found the new empty child navigation file contained an
extra self-link. After that correction, the first protected-file run found the
evidence still described external deployment work as a local acceptance gap.
No product or server contract failure occurred; the page now records those
independent release actions under Next and the M27 review instead.
<!-- /run -->

<!-- run -->
### Run 5

```yaml
result: pass
failures: 0
```

```shell
pnpm spec:validate
pnpm spec:first
JJ_STORE_CHECK_BASE=05e60a957b14dd0ca9f41cc61df152d5862d5965 JJ_STORE_CHECK_REVISION=@ pnpm check:progress
```

**Notes**

All eight specification validators accepted 4,828 chapters and 213
requirements. Spec-first mapped the one protected file, and exact PR-range
progress accepted 190 tasks and 1,119 evidence records.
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

jj-store 0.2.0; Node 26.13.1; Vite 8.3.8; pnpm 10.32.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Browser asset manifest version 1 is unchanged. No API, authorization, server
configuration, repository, RustFS, R2 or backup format changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Retain every hosted Server and Agents Settings asset while grouping one shared,
already-eager controller helper so the complete lazy production closure remains
inside the native server's fixed browser inventory. Independent Help staging is
outside this UI-only repair; the aggregate command reached it only after the
browser build passed, then stopped at the local 30-GiB Rust-build free-space
floor. The cleanup preview found no eligible disposable target and removed no
protected state. Hosted CI owns the fresh aggregate rerun.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Push the verified repair, follow exact-head CI, merge through normal protection,
then publish and live-qualify the hosted image.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: JST-UI-005 and JST-API-001 retain separate lazy views, the complete allowlist and the fixed 256-entry and 16,384-byte server bounds; only an already-eager shared helper changes chunk ownership.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M27 remains In progress; the repair reopens hosted browser qualification without closing image publication, live deployment, platform, provider, storage, desktop-delivery or visual gates.
```
<!-- /evidence-field -->
