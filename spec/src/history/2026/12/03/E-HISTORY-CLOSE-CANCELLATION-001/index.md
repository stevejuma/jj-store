---
schema: 1
id: E-HISTORY-CLOSE-CANCELLATION-001
---

# E-HISTORY-CLOSE-CANCELLATION-001

<!-- evidence-field:id markdown -->
## Id

E-HISTORY-CLOSE-CANCELLATION-001
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-03
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M33.4
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-ARCH-007
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- crates/jj-history-service/src/jobs.rs
- spec/src/current/contracts/architecture/26-reusable-agent-workflows.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-history-service/tests/admission.rs#close_cancels_and_waits_for_actual_preparation_exit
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
GitHub Actions 47093699209 / Standard Rust tests shard 3/4 / close_cancels_and_waits_for_actual_preparation_exit
```

**Notes**

57 passed, one failed, 291 not run after fail-fast. Cancelled preflight created a cache: status can observe removal before finish publishes cancellation on another runtime thread. Same-source full run passes, demonstrating timing sensitivity.
<!-- /run -->
<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Final-head hosted exact admission/lifecycle regression and selected library
  suite; local Rust build is blocked by 3.5 GiB free against the managed 30 GiB
  floor.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

Frozen Rust 1.99.0 / Tokio; current 0.2.0 source; generated release 0.3.0 candidate.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No public API, cache format, storage or wire changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Cancel the owned preparation token under the entry lock before removing its handle. Keep original cleanup join, reader drain, blocked-preflight assertion and no-cache assertion. Standard Rust CI selects the history library and direct consumers. UI lanes are out of scope.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Complete hosted checks before merging, then regenerate release PR 118. The previously observed backend job timeout remains separately under investigation.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-ARCH-007 now explicitly orders cancellation before observable handle
  removal, preserving source admission and drained cleanup.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M33.4 remains In progress; no Notes, provider, distribution or native UI
  qualification is claimed.

```
<!-- /evidence-field -->

