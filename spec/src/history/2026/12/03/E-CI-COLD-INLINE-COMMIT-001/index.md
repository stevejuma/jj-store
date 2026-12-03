---
schema: 1
id: E-CI-COLD-INLINE-COMMIT-001
---

# E-CI-COLD-INLINE-COMMIT-001

<!-- evidence-field:id markdown -->
## Id

E-CI-COLD-INLINE-COMMIT-001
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

- catalog/components/store-stack-workspace/StoreStackWorkspaceCommands.stories.svelte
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
GitHub Actions run 47097780589 / Storybook shard 2/3 segment 5/12 / InlineCommitWithStagedFilesAndHunks
```

**Notes**

104 pass, one fails before commands because the lazy stack region has not mounted within the implicit one-second query budget.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook -- catalog/components/store-stack-workspace/StoreStackWorkspaceCommands.stories.svelte -t InlineCommitWithStagedFilesAndHunks
```

**Notes**

Fresh process exact target passes (one test; five unselected). Await the actual named stack region within the established five-second workspace transition budget. Commit, staging, layout and accessibility assertions are unchanged.
<!-- /run -->
<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Complete cold shard 5/12 and final-head complete hosted catalog acceptance.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

Node 24.15.0 local; hosted Node 22.23.5; frozen Storybook 10.6.9 and Vitest 5.1.2.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Fixture readiness only; no product or persisted contract changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Cold inline-commit play awaits the owning lazy view rather than starting commands during initial loading. The unchanged canonical workspace transition budget also governs this initial readiness query. Full source interaction/accessibility remains required.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Require complete final-head CI before merging the qualification repairs, then refresh the release candidate.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-UI-005/010 now explicitly apply mounted-view readiness to inline
  commit acceptance; the existing workspace transition budget and every command
  assertion remain intact.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress; this readiness repair does not qualify
  publication or visual baselines.

```
<!-- /evidence-field -->

