---
schema: 1
id: E-HOSTED-HISTORY-IMPORT-CI-007
---

# E-HOSTED-HISTORY-IMPORT-CI-007

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-HISTORY-IMPORT-CI-007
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

Enclosing Jujutsu change qlytnwpw. The native regression source is fbea58b8e61b0b12b4184c1dde08d9bd21b3afe6.
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- crates/jj-store-server/src/history_import/hosted.rs
- crates/jj-store-server/src/history_import/hosted/tests.rs
- crates/jj-store-cli/src/agent_commands/history.rs
- crates/jj-store-cli/src/agent_commands/history/tests.rs
- spec/src/current/progress/M18/history/M18.10/index.md
- spec/src/history/2026/12/04/E-HOSTED-HISTORY-IMPORT-CI-007/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-server/src/history_import/hosted/tests.rs#hosted_uploads_are_scoped_sanitized_and_receipt_backed
- crates/jj-store-cli/src/agent_commands/history/tests.rs#hosted_history_keeps_jj_global_repository_separate
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown

```

```shell
pnpm dev:cargo -- test --locked -p jj-store-server --lib hosted_uploads_are_scoped_sanitized_and_receipt_backed
pnpm dev:cargo -- test --locked -p jj-store --lib hosted_history_keeps_jj_global_repository_separate
```

**Notes**

[GitHub Actions job 144716748867](https://github.com/stevejuma/jj-store/actions/runs/47236436060/job/144716748867) checked out the feature source itself and executed both named regressions. Each reported one passing test and zero failures. The hosted manager test verified repository scoping, credentials and state-path redaction across Codex, Cursor and OpenCode, exact publication deduplication and receipt recovery with a recreated manager. The CLI parser test verified both repository arguments on the same invocation. The subsequent feature change only regenerated CLI Help and recorded evidence.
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

Ubuntu 22.04 x86-64 with Rust 1.99.0 and the locked repository dependencies.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Three supported transcript inputs, sanitized preview and durable import receipts, and the hosted CLI parser arguments.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Focused native regressions with the in-memory repository fixture. The real RustFS and authenticated browser restart gate is separate.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Qualify the independently built CLI and authenticated browser with a restarted native service backed by real RustFS.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: This evidence-only change preserves JST-COLLAB-018. It records the focused regressions against the pushed source.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M18.10 remains In progress until the real RustFS gate passes.

```
<!-- /evidence-field -->

