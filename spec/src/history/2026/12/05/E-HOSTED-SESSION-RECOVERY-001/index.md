---
schema: 1
id: E-HOSTED-SESSION-RECOVERY-001
---

# E-HOSTED-SESSION-RECOVERY-001

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-SESSION-RECOVERY-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M8a.10
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-API-012
- JST-DOC-002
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

- web/src/lib/api/browser-session.ts
- web/src/lib/controller/production-store-lifecycle.svelte.ts
- web/tests/vite/production-store-bootstrap.test.ts
- spec/src/current/contracts/api/04-requirements.md
- spec/src/current/contracts/api/05-bootstrap-and-browser-admission.md
- spec/src/current/contracts/documentation/14-hosted-deployment.md
- spec/src/current/verification/api.md
- spec/src/current/progress/M8a/index.md
- docs/maintenance/coverage.json
- spec/src/history/2026/12/05/E-HOSTED-SESSION-RECOVERY-001/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- web/tests/vite/production-store-bootstrap.test.ts#authenticated bootstrap expires a stale cookie and returns to login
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
/Users/stevejuma/code/lapismd/jj-store/node_modules/.bin/vitest run --config web/vite.config.ts web/tests/vite/production-store-bootstrap.test.ts
```

**Notes**

The new live-failure regression failed before the implementation because the
controller remained `bootstrapping` after `/v1/bootstrap` returned
`401 session_expired`; the other four bootstrap tests passed.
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
/Users/stevejuma/code/lapismd/jj-store/node_modules/.bin/vitest run --config web/vite.config.ts web/tests/vite/production-store-bootstrap.test.ts
```

**Notes**

All five tests pass. The new regression proves the bounded request sequence:
failed bootstrap, cookie-expiring logout, one bootstrap retry and an
unauthenticated session status check that settles on the login state. Every
request uses same-origin credentials and none sends an Authorization header.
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
pnpm docs:review application "Reviewed stale hosted-session bootstrap recovery against the browsing and settings guides; existing login guidance remains accurate because the client reuses the documented token and passkey entry surfaces."
```

**Notes**

The mapped `application` topic covers `web/src`. The review refreshed its
source fingerprint after confirming that the existing browsing and settings
guides already describe the token/passkey login surfaces used by recovery.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm web:check
```

**Notes**

The conversations client build and Svelte check passed with zero errors and
zero warnings under Node.js 24.15.0.
<!-- /run -->

<!-- run -->
### Run 5

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:ui-ownership
```

**Notes**

The UI ownership validator passed: one validator, 4,894 chapters and 213
requirements.
<!-- /run -->

<!-- run -->
### Run 6

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
JJ_STORE_VALIDATION_RUNTIME=native pnpm docs:check
```

**Notes**

The documentation checker stopped before generating Rust references because
the repository build-storage guard measured 2.4 GiB free against its 30 GiB
minimum. It found no managed target eligible for cleanup. No documentation
assertion ran or failed.
<!-- /run -->

<!-- run -->
### Run 7

```yaml
result: fail
failures: 2
hasNote: true
noteEncoding: markdown
```

```shell
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first --base main --head @
```

**Notes**

Both pre-finalization checks correctly rejected the draft evidence: `partial`
is not a governed evidence result and the new mapped documentation fingerprint
was not yet listed in the evidence files. The evidence was corrected before the
final reruns.
<!-- /run -->

<!-- run -->
### Run 8

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
/Users/stevejuma/code/lapismd/jj-store/node_modules/.bin/vitest run --config web/vite.config.ts web/tests/vite/production-store-bootstrap.test.ts
pnpm exec prettier --check docs/maintenance/coverage.json spec/src/current/contracts/api/04-requirements.md spec/src/current/contracts/api/05-bootstrap-and-browser-admission.md spec/src/current/contracts/documentation/14-hosted-deployment.md spec/src/current/progress/M8a/index.md spec/src/current/verification/api.md spec/src/history/2026/12/05/E-HOSTED-SESSION-RECOVERY-001/SUMMARY.nav.md spec/src/history/2026/12/05/E-HOSTED-SESSION-RECOVERY-001/index.md spec/src/history/2026/12/05/SUMMARY.nav.md spec/src/history/2026/12/05/index.md web/src/lib/api/browser-session.ts web/src/lib/controller/production-store-lifecycle.svelte.ts web/tests/vite/production-store-bootstrap.test.ts
pnpm docs:review
pnpm exec spec-validator doctor --json
pnpm exec spec-validator validate --json
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first --base main --head @
```

**Notes**

The final regression rerun passed all five cases; every changed file matches
Prettier; documentation fingerprints validate; Spec Validator doctor and all
eight enabled validators pass (4,894 chapters and 213 requirements); progress
passes for 192 tasks and 1,147 evidence records; and spec-first passes for four
protected files and three canonical chapters. Doctor retains only the existing
script-alias warning.
<!-- /run -->

<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Run the documentation checker and focused cold built-browser lifecycle
  acceptance on a host with at least 30 GiB free build storage.
- The aggregate `spec-validator check --json` remains out of scope locally
  because its first documentation lane has the same disk blocker, while its
  validator-only portion passes and repository policy reserves unrelated full
  suites for CI.
- Retain hosted CI results for the exact pushed head before merge.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

Node.js 24.15.0, pnpm 10.32.1, Vitest 5.1.2 and jj-store 0.4.0 source at
`27143e592df58150e958efd9b5f0f6f17ce4f1c4`.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No persisted format, public DTO, route or cookie format changes. The browser
reuses the version-1 bootstrap and session logout/status contracts.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Authenticated first-party browser startup only. An exact `session_expired`
bootstrap response expires the stale HttpOnly cookie through the existing
logout route, retries bootstrap once and then presents token/passkey login.
Other bootstrap errors retain the existing fail-closed path.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Complete the disk-blocked documentation and cold hosted browser checks in CI,
then retain this case in the M8a.10 session regression gate.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-API-012 and JST-DOC-002 now require one bounded stale-cookie expiration and bootstrap retry before presenting documented login recovery.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M8a.10 remains Done; this closes a hosted reload recovery defect without changing its remaining retention gate.

```
<!-- /evidence-field -->

