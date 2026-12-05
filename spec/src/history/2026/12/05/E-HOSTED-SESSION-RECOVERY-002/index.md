---
schema: 1
id: E-HOSTED-SESSION-RECOVERY-002
---

# E-HOSTED-SESSION-RECOVERY-002

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-SESSION-RECOVERY-002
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

- docs/maintenance/coverage.json
- web/src/lib/controller/production-session-state.svelte.ts
- web/src/lib/controller/production-store-bootstrap.ts
- web/src/lib/controller/production-store-lifecycle.svelte.ts
- spec/src/history/2026/12/05/E-HOSTED-SESSION-RECOVERY-002/index.md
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
pnpm check:architecture
```

**Notes**

Hosted PR run 47514746562, job 145657816306, reproduced locally and rejected
`production-store-lifecycle.svelte.ts` at 317 counted lines against the 300-line
production-module limit. The stale-session bootstrap and source guard were
extracted into `production-store-bootstrap.ts` without changing behavior.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:architecture
/Users/stevejuma/code/lapismd/jj-store/node_modules/.bin/vitest run --config web/vite.config.ts web/tests/vite/production-store-bootstrap.test.ts
JJ_STORE_VALIDATION_RUNTIME=native pnpm web:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:ui-ownership
pnpm docs:review
pnpm exec spec-validator validate --json
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
pnpm exec prettier --check docs/maintenance/coverage.json spec/src/history/2026/12/05/E-HOSTED-SESSION-RECOVERY-002/index.md spec/src/history/2026/12/05/E-HOSTED-SESSION-RECOVERY-002/SUMMARY.nav.md spec/src/history/2026/12/05/index.md spec/src/history/2026/12/05/SUMMARY.nav.md web/src/lib/controller/production-session-state.svelte.ts web/src/lib/controller/production-store-bootstrap.ts web/src/lib/controller/production-store-lifecycle.svelte.ts
```

**Notes**

Architecture passes for 2,142 modules, the exact regression remains 5/5, and
the web build/type check retains zero Svelte errors and warnings. UI ownership
and all eight Spec Validator validators pass with 4,896 chapters and 213
requirements; progress passes for 192 tasks and 1,148 evidence records; mapped
documentation and formatting checks pass.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first --base main --head @
```

**Notes**

Spec-first passes for six protected files and three canonical chapters after the
append-only evidence correction.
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

Node.js 24.15.0, pnpm 10.32.1, Vitest 5.1.2 and jj-store 0.4.0 source based on
`a13648fafa2e7ef6d15444de13a41bd09f4ad247`.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No persisted format, public DTO, route or cookie format changes. The extraction
only restores the governed production-module size boundary.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

The hosted CI architecture repair extracts the already-qualified stale-session
bootstrap and source guard from the oversized lifecycle module. Runtime request
ordering, abort propagation and fail-closed behavior remain unchanged.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Push the corrected exact head and retain hosted CI separately from
E-HOSTED-SESSION-RECOVERY-001's documentation and cold-browser gap.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: JST-API-012 and JST-DOC-002 retain the bounded stale-session recovery contract; this follow-up only extracts its source boundary.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M8a.10 remains Done; the architecture repair does not promote the documentation or cold-browser gaps retained by E-HOSTED-SESSION-RECOVERY-001.

```
<!-- /evidence-field -->
