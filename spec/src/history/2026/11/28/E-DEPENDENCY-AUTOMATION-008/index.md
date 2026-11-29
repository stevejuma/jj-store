---
schema: 1
id: E-DEPENDENCY-AUTOMATION-008
---

# E-DEPENDENCY-AUTOMATION-008

<!-- evidence-field:id markdown -->
## Id

E-DEPENDENCY-AUTOMATION-008
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M30
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-ARCH-005
- JST-UI-001
- JST-DOC-002
- JST-GOV-002
- JST-GOV-007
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

- .gitignore
- catalog/components/store-application/AgentChatFeedback.stories.svelte
- catalog/components/store-application/AgentProviderConfiguration.stories.svelte
- docs/maintenance/coverage.json
- scripts/validation/Dockerfile
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/history/2026/11/28/E-DEPENDENCY-AUTOMATION-008/index.md
- spec/src/history/2026/11/28/E-DEPENDENCY-AUTOMATION-008/SUMMARY.nav.md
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
failures: 3
hasNote: true
noteEncoding: markdown
```

```shell
GitHub PR checks 46193468440
GitHub Pages 46193468214
```

**Notes**

Pages rejected the stale `local` documentation fingerprint. Storybook shards 1
and 2 exposed two Chromium 1.65 computed-style serialization changes while the
validator still pinned Playwright 1.63. No production behavior failed.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook catalog/components/store-application/AgentProviderConfiguration.stories.svelte -t AddAgentDiscoversUnsavedProvidersAndUsesSettingsRows
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook catalog/components/store-application/AgentProviderConfiguration.stories.svelte
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook catalog/components/store-application/AgentChatFeedback.stories.svelte -t UncertainRequestKeepsOneStatusLineWithDismissibleToastRecovery
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook catalog/components/store-application/AgentChatFeedback.stories.svelte
```

**Notes**

Both original regressions pass exactly. Their complete files pass 3/3 and 5/5.
The assertions retain exact logical end alignment, nowrap and stable height.
<!-- /run -->

<!-- run -->
### Run 3

```yaml
result: fail
failures: 3
hasNote: true
noteEncoding: markdown
```

```shell
pnpm docs:review local "Confirmed redb 5 changes only disposable prepared scratch internals; local, Git, and conversion guide behavior remains unchanged."
pnpm docs:review history-client "Confirmed lossless-json 4.3.4 preserves the published jj-history exports, native schema handling, admitted history operations, and explicit handle closure."
JJ_STORE_VALIDATION_RUNTIME=native pnpm docs:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:governance
```

**Notes**

Documentation review accepted `local` and `history-client`; the build then
stopped only because this Mac lacks `uv`. Governance passed 34 dependency and
120/122 wider assertions; two archive-install cases require registry metadata
absent from the deliberately pruned local pnpm cache. Hosted CI owns both
environmental prerequisites.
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

Formatting is clean. Progress validates 187 tasks and 1,073 evidence records;
specification validation covers 4,724 chapters and 212 requirements. Spec-first
maps five protected files through the public-distribution chapter.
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

Playwright and Chromium 1.65.1; Vitest 5.1.1; Storybook 10.6.8; pnpm 10.32.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No authoritative, portable or persisted product format changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Repair hosted-only dependency qualification failures, align the shared
validator with the accepted browser version, refresh exact documentation
fingerprints and ignore QMD's generated local lock database. No product
behavior, public API or visual baseline changes.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Require the complete hosted pull-request gate, merge the consolidated change,
close superseded dependency pull requests and verify the exact main image.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: The repaired assertions preserve JST-UI-001 interaction and responsive
  layout behavior, while documentation review, validator alignment and the
  generated-lock ignore preserve JST-ARCH-005, JST-DOC-002, JST-GOV-002 and
  JST-GOV-007 without waivers.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress; this correction qualifies dependency intake
  without closing its existing release, platform or provider gaps.
```
<!-- /evidence-field -->
