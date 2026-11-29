---
schema: 1
id: E-DEPENDENCY-AUTOMATION-016
---

# E-DEPENDENCY-AUTOMATION-016

<!-- evidence-field:id markdown -->
## Id

E-DEPENDENCY-AUTOMATION-016
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M30
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-ARCH-005
- JST-PUB-001
- JST-PUB-004
- JST-PUB-005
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

- crates/jj-store-wal/tests/workflow_store.rs
- spec/src/current/contracts/publication/01-publication-and-recovery.md
- spec/src/history/2026/11/29/E-DEPENDENCY-AUTOMATION-016/index.md
- spec/src/history/2026/11/29/E-DEPENDENCY-AUTOMATION-016/SUMMARY.nav.md
- spec/src/history/2026/11/29/SUMMARY.nav.md
- spec/src/history/2026/11/29/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-wal/tests/workflow_store.rs#workflow_manifest_timeouts_keep_atomic_visibility_and_original_receipts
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
GitHub PR #106 / Standard Rust tests (shard 4/4)
```

**Notes**

The Cargo-only source PR passed 267 tests before the workflow manifest timeout
case exceeded its 50-millisecond outer guard while unwrapping the expected
pre-commit `OutcomeUnknown`. The same shard passed on npm PR #105 and action PR
#104. All other Cargo PR standard and affected-backend shards passed, identifying
scheduling-sensitive test infrastructure rather than a dependency regression.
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
for run in 1 2 3; do
  pnpm dev:cargo -- test --locked -p jj-store-wal --test workflow_store \
    workflow_manifest_timeouts_keep_atomic_visibility_and_original_receipts -- \
    --exact
done
pnpm dev:cargo -- check --locked -p jj-store-wal
```

**Notes**

The exact updated-lock regression passed 1/1 before the repair and 3/3 after it,
each post-repair run completing within 0.10 seconds. The owning `jj-store-wal`
package check and Rust formatting passed. Only the immediate pre-commit branch
receives a five-second hang guard; the deliberately pending post-commit write
still must time out after 50 milliseconds. No product assertion changed.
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

Formatting, progress integrity and specification validation passed. Spec-first
rejected the initial CI-execution chapter because `jj-store-wal` maps to the
publication contract. The evidence moved to its owning publication chapter;
the mapping rule and protected path were not weakened.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm format:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:validate
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first
```

**Notes**

Formatting, progress integrity, specification validation and protected-path
coverage pass with the owning publication chapter and immutable evidence.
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

The qualifying lock retains sha2 0.11.2, globset 0.4.22 and clap 4.6.10.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No authoritative, portable or persisted product format changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Stabilize one workflow manifest fault regression against hosted scheduling delay
without changing atomic visibility, receipt identity, replay or recovery checks.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Require complete green hosted checks on the consolidation before merge.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: JST-PUB-001, JST-PUB-004 and JST-PUB-005 retain manifest visibility,
  receipt identity and unknown-outcome semantics. JST-ARCH-005 still requires
  hosted qualification. Only the test hang guard changes.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress pending consolidation merge and exact signed
  main-image qualification.
```
<!-- /evidence-field -->
