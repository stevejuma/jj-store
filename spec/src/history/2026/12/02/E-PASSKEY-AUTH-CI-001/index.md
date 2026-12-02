---
schema: 1
id: E-PASSKEY-AUTH-CI-001
---

# E-PASSKEY-AUTH-CI-001

<!-- evidence-field:id markdown -->
## Id

E-PASSKEY-AUTH-CI-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M27
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-GOV-002
- JST-API-012
- JST-SEC-002
- JST-SEC-006
- JST-UI-011
- JST-DOC-002
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-02
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- crates/jj-store-http/src/contract/tests.rs
- docs/maintenance/coverage.json
- web/src/lib/controller/production-browser-sessions.ts
- web/src/lib/controller/production-session-state.svelte.ts
- web/src/lib/controller/production-store-controller.svelte.ts
- spec/src/current/progress/M27/index.md
- spec/src/history/2026/12/02/E-PASSKEY-AUTH-CI-001/index.md
- spec/src/history/2026/12/02/E-PASSKEY-AUTH-CI-001/SUMMARY.nav.md
- spec/src/history/2026/12/02/index.md
- spec/src/history/2026/12/02/SUMMARY.nav.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-http/src/contract/tests.rs#contract_inventory_covers_security_methods_media_and_task_bodies
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: fail
failures: 1
```

```shell
pnpm check:architecture
```

**Notes**

Hosted PR run `46853397548`, job `143363899240`, and the exact local
reproduction rejected `production-store-controller.svelte.ts` at 304 counted
lines against the unchanged 300-line production budget.
<!-- /run -->

<!-- run -->
### Run 2

```yaml
result: pass
failures: 0
```

```shell
pnpm check:architecture
```

**Notes**

Run `jj-store-validation-4c0a20f2-30b4-4746-ae2a-e1c61055a05b` passed all
2,128 governed modules after moving active-repository ownership into session
state and passkey action construction into the browser-session adapter. The
controller is 298 counted lines; no allowance or checker changed.
<!-- /run -->

<!-- run -->
### Run 3

```yaml
result: pass
failures: 0
```

```shell
pnpm web:check
pnpm check:ui-ownership
```

**Notes**

Web diagnostics passed with zero errors and warnings in
`jj-store-validation-7d722f73-fa31-4550-9de2-e625637eb0b7`; UI ownership and
specification validation passed in
`jj-store-validation-5d1ddda2-19dd-41a9-a3b9-5685c851c764`.
<!-- /run -->

<!-- run -->
### Run 4

```yaml
result: pass
failures: 0
```

```shell
pnpm spec:first
pnpm check:progress
```

**Notes**

Spec-first mapped all three protected controller files to this fresh evidence in
`jj-store-validation-1807f9bc-bf68-42f1-968c-3eeb88ee6554`. Progress then
accepted 190 tasks and 1,113 evidence records in
`jj-store-validation-0674969f-fa94-4529-9a55-b850d4adf04c`.
<!-- /run -->

<!-- run -->
### Run 5

```yaml
result: fail
failures: 1
```

```shell
pnpm build
```

**Notes**

Hosted run `46858144394`, job `143380672483`, built the application and then
rejected the stale application documentation fingerprint. The existing passkey
and session pages remained accurate; no product or documentation copy failed.
<!-- /run -->

<!-- run -->
### Run 6

```yaml
result: pass
failures: 0
```

```shell
pnpm docs:review application "Reconfirmed existing passkey and session documentation after composition-only controller extraction; behavior and pages remain unchanged."
pnpm docs:check
```

**Notes**

The focused review refreshed only the application source fingerprint with its
composition-only explanation. Run
`jj-store-validation-63bb67c6-79ea-49c5-b587-18bdafb84235` built all 145 files,
rendered nine diagrams in both themes and passed strict links and anchors.
<!-- /run -->

<!-- run -->
### Run 7

```yaml
result: fail
failures: 1
```

```shell
node scripts/ci-tests.mjs run ordinary
```

**Notes**

Hosted run `46860555487`, standard Rust shard 3/4 job `143394535427`, found
the integrated contract inventory still expected 206 paths after six passkey
routes raised the actual total to 212.
<!-- /run -->

<!-- run -->
### Run 8

```yaml
result: fail
failures: 1
```

```shell
pnpm validate:docker validation:rust test -p jj-store-http contract::tests::contract_inventory_covers_security_methods_media_and_task_bodies -- --exact --nocapture
```

**Notes**

After updating the route totals and naming all six paths, governed run
`jj-store-validation-988e0c8c-4596-4e88-be4e-c6c526f079be` exposed the retained
repository-parameter assumption. The passkey routes instead require explicit
session security and no repository parameter.
<!-- /run -->

<!-- run -->
### Run 9

```yaml
result: pass
failures: 0
```

```shell
pnpm validate:docker validation:rust test -p jj-store-http contract::tests::contract_inventory_covers_security_methods_media_and_task_bodies -- --exact --nocapture
```

**Notes**

Run `jj-store-validation-533475ee-22d2-477d-8528-25de138e8cd4` passed the exact
test after asserting 212 total paths, 122 nonlocal paths, all six WebAuthn
routes, public-or-session authentication ceremonies, session-only management
and no repository parameter.
<!-- /run -->

<!-- run -->
### Run 10

```yaml
result: pass
failures: 0
```

```shell
pnpm validate:docker validation:rust check -p jj-store-http --tests --locked
```

**Notes**

Governed run `jj-store-validation-f6ccdcfa-bd93-411d-9e09-3c41c1c41cfb`
passed the affected package check after the HTTP contract inventory repair.
<!-- /run -->

<!-- run -->
### Run 11

```yaml
result: pass
failures: 0
```

```shell
pnpm format:check
pnpm spec:validate
pnpm spec:first
pnpm check:progress
pnpm history:check
```

**Notes**

The final qualification tree passed formatting in
`jj-store-validation-0938787b-1671-4029-8d2b-ec6356e59b7a`, specification
validation in `jj-store-validation-0417251e-56c1-4fc4-b0db-504291ee90a6`,
spec-first in `jj-store-validation-aca34580-6144-41f1-bb5c-0aa5131697df`,
progress bookkeeping in
`jj-store-validation-99837a98-c6a0-41d2-a666-6463e460b37a` and history
contracts in `jj-store-validation-819f2abc-dc7a-4a06-8c1e-8ae014b650cc`.
<!-- /run -->

<!-- run -->
### Run 12

```yaml
result: fail
failures: 1
```

```shell
pnpm spec:build
pnpm spec:links
node scripts/docs.mjs render
```

**Notes**

Hosted Pages run `46865106477`, job `143404301924`, rendered the specification
and validated all 132,614 local references, then rejected the stale HTTP
documentation fingerprint after the integrated contract-inventory assertion
changed. The HTTP reference itself remained accurate.
<!-- /run -->

<!-- run -->
### Run 13

```yaml
result: pass
failures: 0
```

```shell
pnpm docs:review http "Reconfirmed the HTTP reference after adding passkey routes to the integrated contract inventory; route behavior and documentation remain unchanged."
pnpm docs:check
```

**Notes**

Run `jj-store-validation-3d6d403a-7d4f-400f-b991-13f3fe93cd16` rendered nine
diagrams in both themes, built all 145 documentation files and passed strict
link and anchor validation after refreshing only the HTTP review fingerprint.
The review command left `coverage.json` non-normalized; format run
`jj-store-validation-ef302e51-cd09-4cd4-95c1-abdc193ea906` caught that single
failure, and `jj-store-validation-1882cafd-1fab-4aea-ba8e-71e043ad5169` passed
after Prettier normalized the file without changing its content.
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

jj-store 0.2.0 source; Node 22.22.0; pnpm 10.32.1; spec-validator 0.2.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No public contract, stored record, repository, RustFS, R2 or backup format change.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Repair the passkey PR's architecture-budget failure through controller-only
composition and complete the integrated HTTP inventory for all six passkey
routes, preserving token recovery, current-authorization checks, browser session
restoration and local/remote passkey behavior.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Land the green passkey PR and qualify its published image on jj.ju.ma.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: The composition-only repair preserves JST-API-012, JST-SEC-002/006 and
  JST-UI-011 passkey, session, current-authorization and recovery behavior.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M27 remains In progress; this repair qualifies no outstanding gate.
```
<!-- /evidence-field -->
