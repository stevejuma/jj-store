---
schema: 1
id: E-DEPENDENCY-AUTOMATION-009
---

# E-DEPENDENCY-AUTOMATION-009

<!-- evidence-field:id markdown -->
## Id

E-DEPENDENCY-AUTOMATION-009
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

- catalog/components/store-forge/StoreForgeFloating.stories.svelte
- spec/src/current/contracts/ui/01-storybook-presentation-catalog.md
- spec/src/history/2026/11/28/E-DEPENDENCY-AUTOMATION-009/index.md
- spec/src/history/2026/11/28/E-DEPENDENCY-AUTOMATION-009/SUMMARY.nav.md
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
failures: 2
hasNote: true
noteEncoding: markdown
```

```shell
GitHub PR checks 46195938599 job 141137283434
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook catalog/components/store-forge/StoreForgeFloating.stories.svelte -t ComposerWindowPreservesItsEditorThroughWindowControls
```

**Notes**

Hosted shard 2 and the exact local reproduction timed out after 60 seconds.
Playwright 1.65 correctly refused to release over the canvas root because the
floating composer intercepted that coordinate.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook catalog/components/store-forge/StoreForgeFloating.stories.svelte -t ComposerWindowPreservesItsEditorThroughWindowControls
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook catalog/components/store-forge/StoreForgeFloating.stories.svelte
```

**Notes**

The exact case and complete story file pass 1/1 in fresh native browser runs.
Vitest 5 pointer input performs real press, coordinate move and release events;
the original retained-editor, position, resize and responsive assertions remain.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm format:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:validate
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first
```

**Notes**

Formatting is clean. Progress validates 187 tasks and 1,074 evidence records;
specification validation covers 4,726 chapters and 212 requirements. Spec-first
maps the protected story through its canonical UI chapter.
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

Playwright and Chromium 1.65.1; Vitest 5.1.1; Storybook 10.6.8.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No authoritative, portable or persisted product format changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Repair the floating-pane Storybook interaction exposed by the accepted Vitest
and Playwright upgrades. No production component, API or visual baseline change.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Require the complete hosted pull-request gate before merge.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: The coordinate pointer sequence preserves JST-UI-001 real interaction,
  retained editor state, geometry and responsive bounds without a waiver.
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
