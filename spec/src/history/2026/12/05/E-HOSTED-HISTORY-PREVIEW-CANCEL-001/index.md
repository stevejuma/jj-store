---
schema: 1
id: E-HOSTED-HISTORY-PREVIEW-CANCEL-001
---

# E-HOSTED-HISTORY-PREVIEW-CANCEL-001

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-HISTORY-PREVIEW-CANCEL-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M18.10
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-API-001
- JST-CLI-001
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-05
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- crates/jj-store-cli/src/agent_commands/history.rs
- crates/jj-store-cli/src/agent_commands/history/tests.rs
- crates/jj-store-server/src/history_import/hosted.rs
- crates/jj-store-server/src/history_import/hosted/tests.rs
- docs/maintenance/coverage.json
- spec/src/current/contracts/api/31-local-capture-configuration-editing.md
- spec/src/current/contracts/cli/18-m18-automatic-capture-configuration-and-controls-continued-2.md
- spec/src/current/progress/M18/index.md
- spec/src/current/verification/api.md
- spec/src/current/verification/cli.md
- spec/src/history/2026/12/05/E-HOSTED-HISTORY-PREVIEW-CANCEL-001/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-cli/src/agent_commands/history/tests.rs#failed_hosted_preview_page_is_canceled_before_returning
- crates/jj-store-server/src/history_import/hosted/tests.rs#failed_hosted_preview_is_evicted_without_client_cancel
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
Authenticated production import observation on https://jj.ju.ma
```

**Notes**

Four invalid Cursor previews returned a definitive HTTP 400 page result but
remained in the process-local preview registry. A fifth upload returned HTTP 409
`hosted_history_busy` until the five-minute expiry or a server restart. No
session was accepted. The observation exposed no credential or transcript body.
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
pnpm dev:disk
```

**Notes**

The governed storage report completed and showed only 0.3 GiB free. Local Rust
compilation was therefore not started. Both focused tests are retained and
hosted affected-Rust CI is the compilation and execution gate.
<!-- /run -->

<!-- run -->
### Run 3

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
pnpm docs:review configuration "Reviewed hosted preview failure eviction; server configuration defaults, environment variables, and lifecycle guidance are unchanged."
pnpm docs:review
```

**Notes**

The scoped configuration review passed. The complete review then identified the
separately changed CLI source fingerprint and required its own acknowledgement.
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
pnpm docs:review cli "Reviewed hosted history preview cleanup; best-effort cancellation changes failure resource handling without changing public CLI syntax, installation, or working guides."
pnpm docs:review
```

**Notes**

The scoped CLI review updated the source fingerprint after confirming that the
existing public CLI, installation and working guides remain accurate. The
complete mapped-source documentation review then passed.
<!-- /run -->
<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Pass the focused regression and affected Rust checks in hosted CI.
- Qualify the rebuilt CLI against the restarted real-RustFS service.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

jj-store 0.4.0 source 27143e592df58150e958efd9b5f0f6f17ce4f1c4;
Rust toolchain 1.99.0; hosted protocol 1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No API, package, transcript, receipt or persisted-data format changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

The server evicts a resident preview as soon as asynchronous parsing fails, so
disconnected or older clients cannot consume preview capacity until expiry. A
bounded error tombstone preserves the first authorized Invalid response before
the handle becomes stale.
After the hosted CLI receives an opaque preview handle, any definitive page
failure, validation failure, incomplete pagination or local deadline also
performs a two-second-bounded best-effort cancel before the original error is
returned. Successful previews and unknown confirmation outcomes remain
unchanged.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Use hosted CI to compile and execute the focused transport regression, then
release and run the rebuilt CLI against the production import queue.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-API-001 and JST-CLI-001 now require automatic server eviction and
  best-effort CLI cleanup after definitive preview failures while preserving
  unknown outcomes.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M18.10 remains In progress until the rebuilt CLI and hosted browser
  pass against a restarted native service backed by real RustFS.
```
<!-- /evidence-field -->
