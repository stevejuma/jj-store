---
schema: 1
id: E-HOSTED-PARITY-CI-001
---

# E-HOSTED-PARITY-CI-001

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-PARITY-CI-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M27
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-UI-022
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

- web/src/lib/controller/server-agent-administration.svelte.ts
- spec/src/current/progress/M27/index.md
- spec/src/history/2026/12/02/E-HOSTED-PARITY-CI-001/index.md
- spec/src/history/2026/12/02/E-HOSTED-PARITY-CI-001/SUMMARY.nav.md
- spec/src/history/2026/12/02/index.md
- spec/src/history/2026/12/02/SUMMARY.nav.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- web/tests/vite/server-agent-administration.test.ts#late capability discovery cannot restore a destroyed owner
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
gh api --allow-escape-sequences /repos/stevejuma/jj-store/actions/jobs/143846432008/logs
```

**Notes**

PR head `a07e58c0` failed the hosted architecture gate because
`server-agent-administration.svelte.ts` reached 301 counted lines against the
300-line production limit. The limit and check remained unchanged.
<!-- /run -->

<!-- run -->
### Run 2

```yaml
result: pass
failures: 0
```

```shell
pnpm check:architecture
pnpm exec vitest run --config catalog/vitest.config.ts --project catalog-unit web/tests/vite/server-agent-administration.test.ts
pnpm format:check
```

**Notes**

The exact architecture gate accepted 2,129 modules after teardown compactly
cleared all three visibility flags. All 9 controller tests passed and all
matched source, specification and evidence files retained repository format.
<!-- /run -->

<!-- run -->
### Run 3

```yaml
result: pass
failures: 0
```

```shell
JJ_STORE_CHECK_BASE=05e60a957b14dd0ca9f41cc61df152d5862d5965 JJ_STORE_CHECK_REVISION=@ pnpm check:progress
pnpm spec:validate
pnpm spec:first
```

**Notes**

The exact PR-range progress check accepted the fresh controller evidence. Full
specification validation and the protected-file mapping gate also passed.
<!-- /run -->

<!-- run -->
### Run 4

```yaml
result: fail
failures: 1
```

```shell
pnpm exec prettier --check <changed controller and evidence files>
```

**Notes**

The focused check found only the appended M27 review paragraph needed
normalization; no source or behavior finding occurred.
<!-- /run -->

<!-- run -->
### Run 5

```yaml
result: pass
failures: 0
```

```shell
pnpm exec prettier --write spec/src/current/progress/M27/index.md
pnpm exec prettier --check <changed controller and evidence files>
```

**Notes**

The focused changed-file formatting check passed after normalizing the M27
review paragraph.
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

jj-store 0.2.0; local Node 26.13.1; hosted Node 22.23.5; pnpm 10.32.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No public API, server configuration, repository, RustFS, R2 or backup format
change.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Keep the hosted agent-administration controller within the repository's
production line budget while ensuring teardown clears the added Server Settings
visibility flag with the pre-existing Agent and directory flags.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Verify the fresh exact-head PR and Pages runs, then merge through normal
protections and qualify the published hosted image.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: JST-UI-022 retains the qualified hosted Settings capability and lifecycle contract; the repair only compacts complete controller teardown.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M27 remains In progress; this CI repair qualifies no outstanding image, deployment, platform, provider, storage, desktop-delivery or visual gate.
```
<!-- /evidence-field -->

