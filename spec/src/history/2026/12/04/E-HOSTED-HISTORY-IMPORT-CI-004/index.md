---
schema: 1
id: E-HOSTED-HISTORY-IMPORT-CI-004
---

# E-HOSTED-HISTORY-IMPORT-CI-004

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-HISTORY-IMPORT-CI-004
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M18.10
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-COLLAB-018
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-04
<!-- /evidence-field -->

<!-- evidence-field:revision markdown -->
## Revision

Enclosing Jujutsu change nkxpmoll
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- crates/jj-store-cli/src/agent_commands/history/tests.rs
- docs/maintenance/coverage.json
- spec/src/current/progress/M18/history/M18.10/index.md
- spec/src/history/2026/12/04/SUMMARY.nav.md
- spec/src/history/2026/12/04/index.md
- spec/src/history/2026/12/04/E-HOSTED-HISTORY-IMPORT-CI-004/SUMMARY.nav.md
- spec/src/history/2026/12/04/E-HOSTED-HISTORY-IMPORT-CI-004/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-cli/src/agent_commands/history/tests.rs#hosted_history_keeps_jj_global_repository_separate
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
gh api --allow-escape-sequences repos/stevejuma/jj-store/actions/jobs/144706607129/logs
```

**Notes**

The affected backend job for 4f98f053 failed Clippy because the parser test imported the Subcommand trait explicitly and through its parent's glob import.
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
pnpm dev:cargo -- fmt --all --check
pnpm docs:review cli 'Reviewed the hosted history parser regression imports. The command definitions, arguments and generated reference are unchanged.'
pnpm docs:review
```

**Notes**

The test now imports the Subcommand trait and RepositoryId directly. Formatting passed, and documentation review passed after recording the test-only source fingerprint change.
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

Rust 1.99.0 and Clap 4.6.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

The hosted CLI arguments and generated reference are unchanged.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Local formatting and documentation review of the CLI parser test imports. The native parser regression and Clippy run belong to hosted CI.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Verify the affected backend job and retain the real RustFS acceptance gate.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: JST-COLLAB-018 is unchanged. The test still exercises both repository options with the same arguments and assertions.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M18.10 remains In progress pending the real RustFS qualification.

```
<!-- /evidence-field -->

