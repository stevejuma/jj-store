---
schema: 1
id: E-DEPENDENCY-AUTOMATION-015
---

# E-DEPENDENCY-AUTOMATION-015

<!-- evidence-field:id markdown -->
## Id

E-DEPENDENCY-AUTOMATION-015
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M30
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-ARCH-005
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-11-29
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- .github/dependabot.yml
- .github/workflows/publish-main-image.yml
- .github/workflows/publish-release.yml
- Cargo.lock
- runtime/embedded-rustfs/Cargo.lock
- package.json
- pnpm-lock.yaml
- catalog/fixtures/story-keyboard.ts
- catalog/components/store-appearance/AppearanceComposer.stories.svelte
- catalog/components/store-application/AgentReplyIndependence.stories.svelte
- catalog/components/store-application/AgentSessionState.stories.svelte
- catalog/components/store-application/QueuedAgentMessages.stories.svelte
- catalog/components/store-application/WorkflowHostSettings.stories.svelte
- catalog/components/store-application/WorkspaceFilePresentation.stories.svelte
- catalog/components/store-forge/StoreForge.stories.svelte
- catalog/components/store-forge/StoreForgeFloating.stories.svelte
- catalog/components/store-forge/StoreForgeInlineWorkspace.stories.svelte
- catalog/components/store-forge/StoreForgeWorkspace.stories.svelte
- catalog/components/store-history-query/StoreHistoryQuery.stories.svelte
- catalog/components/store-workflows/StoreWorkflows.stories.svelte
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/contracts/architecture/31-ci-execution.md
- spec/src/current/contracts/compatibility/01-compatibility-and-release.md
- spec/src/current/contracts/ui/42-application-story-parity.md
- spec/src/current/governance/spec-governance.md
- spec/src/current/progress/M30/index.md
- spec/src/history/2026/11/29/E-DEPENDENCY-AUTOMATION-015/index.md
- spec/src/history/2026/11/29/E-DEPENDENCY-AUTOMATION-015/SUMMARY.nav.md
- spec/src/history/2026/11/29/SUMMARY.nav.md
- spec/src/history/2026/11/29/index.md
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
failures: 11
hasNote: true
noteEncoding: markdown
```

```shell
pnpm client:build
pnpm exec vitest run --config catalog/vitest.config.ts --project storybook \
  catalog/components/store-application/AgentReplyIndependence.stories.svelte \
  catalog/components/store-workflows/StoreWorkflows.stories.svelte \
  catalog/components/store-forge/StoreForgeWorkspace.stories.svelte \
  catalog/components/store-application/AgentSessionState.stories.svelte \
  catalog/components/store-history-query/StoreHistoryQuery.stories.svelte \
  catalog/components/store-appearance/AppearanceComposer.stories.svelte \
  catalog/components/store-application/WorkflowHostSettings.stories.svelte \
  catalog/components/store-forge/StoreForge.stories.svelte
```

**Notes**

The macOS regression cohort passed 36 and failed 11 before the keyboard helper.
The identical failures reproduced on current main, after reverting Vitest
5.1.2 to 5.1.1 and Storybook 10.6.9 to 10.6.8, and on the pre-consolidation
Vitest 4/Storybook 10.6.7 stack. Every failure followed a hard-coded
`Control+A` replacement gesture that did not select all text on macOS.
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
pnpm client:build
pnpm exec vitest run --config catalog/vitest.config.ts --project storybook \
  catalog/components/store-application/AgentReplyIndependence.stories.svelte \
  catalog/components/store-workflows/StoreWorkflows.stories.svelte \
  catalog/components/store-forge/StoreForgeWorkspace.stories.svelte \
  catalog/components/store-application/AgentSessionState.stories.svelte \
  catalog/components/store-history-query/StoreHistoryQuery.stories.svelte \
  catalog/components/store-appearance/AppearanceComposer.stories.svelte \
  catalog/components/store-application/WorkflowHostSettings.stories.svelte \
  catalog/components/store-forge/StoreForge.stories.svelte
```

**Notes**

The exact eight-file regression passed 47/47 with the fully updated dependency
set after selection used `Meta+A` on macOS and `Control+A` elsewhere. The same
helper replaced every remaining hard-coded select-all gesture in Storybook.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook
```

**Notes**

Four cold native Storybook segments passed 1,047/1,047 with two intentional
skips: 273 passed and two skipped, then 284, 238 and 252 passed. The earlier
complete native run had passed 1,036, failed 11 and skipped two.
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
pnpm install --frozen-lockfile
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:governance
JJ_STORE_VALIDATION_RUNTIME=native pnpm release:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm web:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm web:test
JJ_STORE_VALIDATION_RUNTIME=native pnpm catalog:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm catalog:test
cargo check --workspace --locked
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:embedded-rustfs
```

**Notes**

The frozen install passed. Governance passed 123/123, release tooling passed
97/97, web checks reported no diagnostics and tests passed 180/180, catalog
checks reported no diagnostics and tests passed 1,221 with one skip, the root
Rust workspace passed its locked check, and the cold embedded RustFS check
passed. A parallel Docker attempt exhausted its owned Docker storage; serialized
native validation passed, so that attempt was classified as infrastructure-only
and no broad Docker prune was performed.
<!-- /run -->

<!-- run -->
### Run 5

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
gh pr checks 104 --repo stevejuma/jj-store
gh pr checks 105 --repo stevejuma/jj-store
```

**Notes**

Both source dependency PRs completed their required hosted checks. PR 105's
three Storybook shards, two application-browser shards, help and static-catalog
browser lanes, web/catalog checks, four standard Rust shards and two affected
backend shards all passed before consolidation.
<!-- /run -->

<!-- run -->
### Run 6

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:check
```

**Notes**

The aggregate reached documentation after validation passed, then the managed
Cargo post-build storage check stopped it. A repository-owned cleanup raised
free space from 26.8 GiB to 31.4 GiB; the required 4.9 GiB target then left
26.7 GiB, below the unchanged 30.0 GiB safety floor. The same worktree target
was cleaned again. No product assertion, specification validation, or source
check failed, and no shared cache, sibling output, Docker volume, protected
fixture, threshold, or unrelated user data was changed. Required hosted checks
remain the aggregate release gate for this consolidation.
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

Accepted cosign-installer 4.1.4; clap 4.6.10; sha2 0.11.2; globset 0.4.22;
Storybook 10.6.9; Vitest 5.1.2; Axe Playwright 4.14.1; CodeMirror view 6.44.0;
Lezer common 1.5.7; Lucide Svelte 1.80.0; Svelte Vite plugin 7.3.2; TanStack
Svelte Query 6.4.7; TanStack Svelte Virtual 3.13.54; Node types 24.19.4; and
Prettier 3.9.10. Retained `@changesets/changelog-github` 0.5.2 with Changesets
CLI v2.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No authoritative, portable or persisted product format changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Combine only compatible dependency patches, keep the coordinated Changesets
release boundary on its qualified versions, and make Storybook text replacement
portable across macOS and Linux without weakening interaction assertions.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Require complete green hosted checks, merge the dependency consolidation, close
superseded dependency PRs, and verify the exact signed multi-platform main image.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-ARCH-005 now records the coordinated Changesets changelog hold and
  unchanged signed-image admission for the accepted compatible cohort.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress pending fresh hosted checks, merge and exact
  signed main-image qualification.
```
<!-- /evidence-field -->
