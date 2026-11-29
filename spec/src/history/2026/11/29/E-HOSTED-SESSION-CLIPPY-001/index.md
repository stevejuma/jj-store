---
schema: 1
id: E-HOSTED-SESSION-CLIPPY-001
---

# E-HOSTED-SESSION-CLIPPY-001

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-SESSION-CLIPPY-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M8a.10
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-API-012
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

- crates/jj-store-server/src/browser_sessions.rs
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
node scripts/ci-exec.mjs targeted-build -- node scripts/ci-build.mjs targeted
```

**Notes**

Hosted job 141605436663 reached the affected server Clippy target and rejected
one `let_and_return` diagnostic in `browser_sessions::resolve_sync`. Returning
the parsed bearer token directly preserves behavior. Local managed Cargo is
blocked at 24.5 GiB free against the unchanged 30.0 GiB storage floor, so the
replacement hosted target is the closing check.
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
node scripts/ci-exec.mjs targeted-build -- node scripts/ci-build.mjs targeted
```

**Notes**

Replacement-head job 141610083441 passes targeted Clippy in 63.63 seconds,
compiles and archives the affected closure, verifies 1,309 test identities and
completes the targeted test command successfully. The correction changes no
browser-session behavior or format.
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

jj-store 0.2.0; Rust 1.99.0; browser-session record version 1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Browser-session records, HTTP contracts, configuration and repository formats
are unchanged.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

The encrypted browser-session resolver returns the already parsed bearer token
directly. This is a behavior-neutral Clippy repair with no session lifetime,
authentication, authorization, API, storage or UI change.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Retain the warning-free affected-server build while the hosted-image publication
and independent backup/read-parity slices continue.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: Returning the parsed token expression directly changes no JST-API-012 behavior or public format.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M8a.10 remains Done on its existing functional evidence; this correction restores the required warning-free affected-server build gate.

```
<!-- /evidence-field -->
