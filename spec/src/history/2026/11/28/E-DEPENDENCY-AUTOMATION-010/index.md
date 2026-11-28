---
schema: 1
id: E-DEPENDENCY-AUTOMATION-010
---

# E-DEPENDENCY-AUTOMATION-010

<!-- evidence-field:id markdown -->
## Id

E-DEPENDENCY-AUTOMATION-010
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M30
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-ARCH-005
- JST-GOV-002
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

- .github/dependabot.yml
- package.json
- pnpm-lock.yaml
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/contracts/ui/01-storybook-presentation-catalog.md
- spec/src/current/governance/06-verification-scope.md
- spec/src/current/progress/M30/index.md
- spec/src/history/2026/11/28/E-DEPENDENCY-AUTOMATION-010/index.md
- spec/src/history/2026/11/28/E-DEPENDENCY-AUTOMATION-010/SUMMARY.nav.md
- spec/src/history/2026/11/28/SUMMARY.nav.md
- spec/src/history/2026/11/28/index.md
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
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
GitHub PR checks 46197319523 job 141141640184
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook catalog/components/store-work/NativeActivity.stories.svelte -t VirtualRowsLazyContextAndAutomaticContinuation
```

**Notes**

Hosted Storybook shard 2 passed 80 stories and failed the Native Activity case.
The unchanged local case reproduced the failure: after continuation grew the
list to 160 rows and the viewport returned to scroll offset zero, row 110 stayed
in the DOM and the first commit link was absent.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook catalog/components/store-work/NativeActivity.stories.svelte -t VirtualRowsLazyContextAndAutomaticContinuation
```

**Notes**

Svelte 5.59.1 failed on the third diagnostic cold run and Svelte 5.59.2 failed
on the second unchanged cold run. Instrumentation confirmed the virtualizer had
advanced to offset zero and first index zero while Svelte retained DOM rows
110-128. Temporary instrumentation and component workarounds were removed.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook catalog/components/store-work/NativeActivity.stories.svelte -t VirtualRowsLazyContextAndAutomaticContinuation
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook catalog/components/store-work/NativeActivity.stories.svelte
pnpm install --frozen-lockfile
```

**Notes**

The exact unchanged case passed eight consecutive cold runs on Svelte 5.57.3;
the complete Native Activity story file then passed 1/1. The manifest retains a
portable `~5.57.3` range, the lock resolves 5.57.3 and frozen installation
accepts the result. Dependabot now holds Svelte 5.58 and newer.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm format:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:validate
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first
```

**Notes**

Formatting, progress, specification validation and spec-first are clean. The
hold remains mapped through the dependency, governance and UI chapters without
changing product code, story assertions or visual baselines.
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

Svelte 5.57.3 retained; Svelte 5.59.1 and 5.59.2 rejected; Vitest 5.1.1;
Playwright and Chromium 1.65.1; Storybook 10.6.8.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No authoritative, portable or persisted product format changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Hold the Svelte line that intermittently leaves shared virtual-row DOM on a
stale range after continuation growth. No production component, assertion,
timeout, accessibility rule or visual baseline changes.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Require the complete hosted pull-request gate before merge.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: Retaining Svelte 5.57.3 preserves JST-UI-001 continuation and bounded
  virtual-row behavior while JST-ARCH-005 and JST-GOV-002 record the rejected
  dependency boundary without a product workaround or test waiver.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress; this dependency correction does not close its
  hosted release, platform or exact-source image gates.
```
<!-- /evidence-field -->
