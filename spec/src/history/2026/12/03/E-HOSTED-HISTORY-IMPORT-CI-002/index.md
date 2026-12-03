---
schema: 1
id: E-HOSTED-HISTORY-IMPORT-CI-002
---

# E-HOSTED-HISTORY-IMPORT-CI-002

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-HISTORY-IMPORT-CI-002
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

2026-12-03
<!-- /evidence-field -->

<!-- evidence-field:revision markdown -->
## Revision

Enclosing Jujutsu change uzykwtqm
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- crates/jj-store-cli/src/agent_commands/history.rs
- docs/maintenance/coverage.json
- spec/src/current/progress/M18/history/M18.10/index.md
- spec/src/history/2026/12/03/index.md
- spec/src/history/2026/12/03/SUMMARY.nav.md
- spec/src/history/2026/12/03/E-HOSTED-HISTORY-IMPORT-CI-002/index.md
- spec/src/history/2026/12/03/E-HOSTED-HISTORY-IMPORT-CI-002/SUMMARY.nav.md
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
gh api --allow-escape-sequences repos/stevejuma/jj-store/actions/jobs/144693250393/logs
```

**Notes**

The second hosted run passed formatting and preflight and reached CLI compilation. Reqwest bearer_auth needs Display, while the existing credential resolver exposes a zeroizing string wrapper.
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
pnpm exec prettier --check docs/maintenance/coverage.json
```

**Notes**

Pass the borrowed string only at the authenticated header boundary. The existing credential stays zeroized and the CLI help does not change. Rust compile verification is tracked in the separate milestone gate.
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

<!-- evidence-field:scope markdown -->
## Scope

Compile repair for the existing authenticated CLI request. No new credential storage.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

Rust 1.99.0, reqwest 0.12 and Node 24.15.0.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Existing repository Bearer authorization header.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Rerun targeted CI against the pushed head.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: The CLI sends the same existing resolved credential through the HTTPS
  client, with no API, help text or receipt format change.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M18.10 retains native and real-store acceptance gates.

```
<!-- /evidence-field -->

