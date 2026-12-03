---
schema: 1
id: E-CI-COLD-STACK-FORM-001
---

# E-CI-COLD-STACK-FORM-001

<!-- evidence-field:id markdown -->
## Id

E-CI-COLD-STACK-FORM-001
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

- JST-UI-005
- JST-UI-010
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- .storybook/vite.config.ts
- catalog/components/store-stack-workspace/StoreStackWorkspaceForms.stories.svelte
- spec/src/current/contracts/ui/07-application-startup.md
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
GitHub Actions run 47018061680 attempts 1 and 2; PR #118 run 47066906074 source Storybook shard 3
```

**Notes**

Each run fails the same form story while the lazy application is still mounting; the README file button is not yet present. 77 other tests pass and two remain governed skips.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook -- --shard=3/12
```

**Notes**

Cold local shard also exposes late folder-open dependency optimization, causing a browser reload and a 60000ms iframe initialization failure after 30 passing tests.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook -- catalog/components/store-stack-workspace/StoreStackWorkspaceForms.stories.svelte -t AssignSelectedChangesWithSettingsRowsAndBranchCommandPicker
```

**Notes**

One exact target passes after awaiting the mounted Unstaged files region and prebundling the folder icon. The command/selection assertions remain unchanged.
<!-- /run -->
<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Complete final-head hosted full interaction/accessibility and static catalog
  acceptance.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

Native Node 26.13.1; temporary installed npm update cohort Vite 8.4.0/Vitest 5.1.2. Hosted checks must install the source frozen lockfile.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No public, storage, route, runtime or persistence changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Cold catalog readiness and deterministic icon prebundling; production code unchanged.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Require complete catalog checks on the final pushed head, then merge and refresh the pending release/dependency PRs.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-UI-005/010 now explicitly govern fixture readiness before commands. Existing views retain matching
  placeholders and accessible mounted controls; test setup now waits for that
  phase and prevents optimizer reloads.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress; this fixture repair does not qualify product
  release or visual baselines.

```
<!-- /evidence-field -->

