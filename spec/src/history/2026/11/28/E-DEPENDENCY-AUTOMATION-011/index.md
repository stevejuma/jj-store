---
schema: 1
id: E-DEPENDENCY-AUTOMATION-011
---

# E-DEPENDENCY-AUTOMATION-011

<!-- evidence-field:id markdown -->
## Id

E-DEPENDENCY-AUTOMATION-011
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M30
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-API-001
- JST-API-004
- JST-GOV-002
- JST-UI-001
- JST-UI-016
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

- catalog/components/store-application/StoreNumericSetting.stories.svelte
- catalog/components/store-application/StoreSearchSettings.stories.svelte
- catalog/components/store-application/StoreServerSettings.stories.svelte
- catalog/components/store-application/capture-harness-play.ts
- catalog/components/store-application/capture-repository-command-play.ts
- catalog/components/store-application/capture-source-table-play.ts
- catalog/components/store-application/capture-status-command-play.ts
- catalog/components/store-workflows/WorkflowTriggers.stories.svelte
- spec/src/current/contracts/api/30-installation-configuration-editing.md
- spec/src/current/contracts/ui/01-storybook-presentation-catalog.md
- spec/src/current/contracts/ui/28-complete-supported-configuration-settings.md
- spec/src/current/governance/06-verification-scope.md
- spec/src/current/governance/spec-governance.md
- spec/src/current/progress/M30/index.md
- spec/src/history/2026/11/28/E-DEPENDENCY-AUTOMATION-011/index.md
- spec/src/history/2026/11/28/E-DEPENDENCY-AUTOMATION-011/SUMMARY.nav.md
- spec/src/history/2026/11/28/SUMMARY.nav.md
- spec/src/history/2026/11/28/index.md
- web/src/lib/ui/store-settings/StoreCaptureCommandFilter.svelte
- web/src/lib/ui/store-settings/StoreCaptureSourceFilters.svelte
- web/src/lib/ui/store-settings/StoreNumericSettingRow.svelte
- web/src/lib/ui/store-threads/StoreThreadCodebase.svelte
- web/tests/browser/local-capture-loading.spec.ts
- web/tests/browser/threads-alignment.spec.ts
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
failures: 6
hasNote: true
noteEncoding: markdown
```

```shell
GitHub PR checks 46199390797 jobs 141149974576 and 141149974588
pnpm exec node scripts/browser-tests.mjs app web/tests/browser/local-capture-loading.spec.ts web/tests/browser/local-capture-settings.spec.ts web/tests/browser/local-server-settings.spec.ts web/tests/browser/threads-alignment.spec.ts -g '<six exact failing cases>'
```

**Notes**

The complete hosted application browser lane and the exact local reproduction
each failed six cases. Axe 4.14 reported only serious
`label-content-name-mismatch` violations: numeric-unit selectors omitted their
visible units, the harness selector omitted its current visible selection,
repository filter options omitted displayed short identities, and the Thread
Codebase trigger omitted its visible count. No rule, assertion or timeout was
changed. The ordinary local wrapper first stopped before Playwright because the
host lacks `uv`; the direct repository browser runner retained the same built
application, fixtures and Playwright configuration.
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
pnpm exec node scripts/browser-tests.mjs app web/tests/browser/local-capture-loading.spec.ts web/tests/browser/local-capture-settings.spec.ts web/tests/browser/local-server-settings.spec.ts web/tests/browser/threads-alignment.spec.ts -g '<six exact failing cases>'
```

**Notes**

The application repair removed every Axe violation and five cases passed. The
remaining case reached later harness interaction and timed out because its
Playwright locator still named only the initial `All harnesses` state after the
control changed to `Codex`. The assertion was kept strict over the complete
allowed visible harness labels; no timeout or behavior assertion changed.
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
pnpm exec node scripts/browser-tests.mjs app web/tests/browser/local-capture-loading.spec.ts -g 'cold grouped Codex configuration and harness-filtered source table retain identities'
pnpm exec node scripts/browser-tests.mjs app web/tests/browser/local-capture-loading.spec.ts
```

**Notes**

The corrected exact case passed 1/1 and the complete owning browser file passed
4/4. Together with Run 2, all six original application regressions pass with
their unchanged complete Axe assertions and exact visible-name checks.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook <five affected story files>
JJ_STORE_VALIDATION_RUNTIME=native pnpm web:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm catalog:check
pnpm check:ui-ownership
JJ_STORE_VALIDATION_RUNTIME=native pnpm format:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:validate
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first
```

**Notes**

The five directly affected Storybook files passed 42/42 interaction and
accessibility cases. Web and catalog checks reported zero Svelte diagnostics;
catalog boundaries, parity and UI ownership passed. Formatting, 187 tasks and
1,076 evidence records, 4,730 specification chapters/212 requirements and the
14-file/5-chapter spec-first map are clean. No visual baseline was changed.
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

Axe 4.14.0; Playwright and Chromium 1.65.1; Vitest 5.1.1; Storybook 10.6.8.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No authoritative, portable or persisted product format changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Retain the accepted Axe dependency and repair application-owned accessible names
so each text-bearing control includes its visible label and current value while
preserving intent, selection, identity, commands and visual presentation.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Require a complete green hosted pull-request gate before merge.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-API-001/004, JST-UI-001 and JST-UI-016 now state that accessible
  presentation retains visible current units, selections, identities and counts;
  no command, authorization, canonical value or persistence contract changes.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress; this accessibility repair does not close the
  hosted exact-source image, release or remaining platform gates.
```
<!-- /evidence-field -->
