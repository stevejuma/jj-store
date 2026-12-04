---
schema: 1
id: E-HOSTED-HISTORY-IMPORT-CI-003
---

# E-HOSTED-HISTORY-IMPORT-CI-003

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-HISTORY-IMPORT-CI-003
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M18.10
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-COLLAB-018
- JST-DOC-002
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-04
<!-- /evidence-field -->

<!-- evidence-field:revision markdown -->
## Revision

Enclosing Jujutsu change twymywor
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- crates/jj-store-cli/src/agent_commands/history.rs
- crates/jj-store-cli/src/agent_commands/history/tests.rs
- docs/maintenance/coverage.json
- spec/src/current/contracts/cli/18-m18-automatic-capture-configuration-and-controls-continued-2.md
- spec/src/current/progress/M18/history/M18.10/index.md
- spec/src/history/2026/12/index.md
- spec/src/history/2026/12/SUMMARY.nav.md
- spec/src/history/2026/12/04/index.md
- spec/src/history/2026/12/04/SUMMARY.nav.md
- spec/src/history/2026/12/04/E-HOSTED-HISTORY-IMPORT-CI-003/index.md
- spec/src/history/2026/12/04/E-HOSTED-HISTORY-IMPORT-CI-003/SUMMARY.nav.md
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
gh api --allow-escape-sequences repos/stevejuma/jj-store/actions/jobs/144696645439/logs
```

**Notes**

Hosted Rust producers compiled successfully. The UI input producer built Vite assets, then failed exact comparison of the CLI Agent reference. Clap's global argument propagation skips a global argument when a child already has its ID. The hosted destination originally reused the ID of Jujutsu's global working-copy option.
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
pnpm docs:review
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
```

**Notes**

Assigned the hosted repository option its own parser identity with the existing public flag and value label. Added a regression passing both options to the same invocation. Formatting, review and evidence gates passed. Exact native execution remains in CI.
<!-- /run -->
<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Run the parser regression and verify the exact generated CLI manual in the
  application and Help build.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Hosted CLI destination parsing and its generated reference.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

Rust 1.99.0 and Clap 4.6.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Published history CLI options and generated Markdown reference.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Verify the hosted CI application input build and retain the real RustFS acceptance gate.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: The CLI chapter explicitly preserves the distinct hosted destination and
  inherited local working-copy options.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M18.10 remains In progress.

```
<!-- /evidence-field -->

