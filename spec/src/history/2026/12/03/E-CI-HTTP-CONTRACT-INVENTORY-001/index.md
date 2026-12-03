---
schema: 1
id: E-CI-HTTP-CONTRACT-INVENTORY-001
---

# E-CI-HTTP-CONTRACT-INVENTORY-001

<!-- evidence-field:id markdown -->
## Id

E-CI-HTTP-CONTRACT-INVENTORY-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M27
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-API-001
- JST-API-011
- JST-GOV-003
- JST-GOV-004
- JST-GOV-011
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-03
<!-- /evidence-field -->

<!-- evidence-field:revision markdown -->
## Revision

Enclosing Jujutsu change srvkzmlx
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Correct the single hosted Rust contract-inventory failure from PR #128 run
47005577944. Hosted server parity added the required non-local
`/v1/operator/settings` OpenAPI path and its focused path assertion, but left
the aggregate inventory expectations at 217 total and 122 non-local paths.
They now reflect 218 total, 95 local and 123 non-local paths. Production routes,
OpenAPI generation, authorization, DTOs and persisted formats are unchanged.
Validation covers the exact failing hosted assertion, source correction and
documentation/progress checks. Fresh exact-head hosted Rust execution remains
the protected merge gate; unrelated product behavior stays outside this
follow-up.
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- crates/jj-store-http/src/contract/tests.rs
- spec/src/current/progress/M27/index.md
- spec/src/history/2026/12/03/E-CI-HTTP-CONTRACT-INVENTORY-001/index.md
- spec/src/history/2026/12/03/E-CI-HTTP-CONTRACT-INVENTORY-001/SUMMARY.nav.md
- spec/src/history/2026/12/03/index.md
- spec/src/history/2026/12/03/SUMMARY.nav.md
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
hasNote: true
noteEncoding: markdown
```

```shell
gh api repos/stevejuma/jj-store/actions/jobs/143919690124/logs --allow-escape-sequences
```

**Notes**

Exact pushed head `1b9b01f3d9b653a6208d3503cddc2ce03bb19ff6`
failed the named `jj-store-http` contract test in ordinary Rust shard 3/4.
The assertion at `contract/tests.rs:372` observed 218 paths while the stale
expectation required 217; 92 other tests passed before nextest stopped.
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
pnpm spec:search -- "HTTP contract inventory security methods media task bodies"
```

**Notes**

The repository wrapper already appends `--`, so forwarding the documented
separator produced `spec-validator search -- '<query>'`, which spec-validator
0.2.1 rejects. This existing search-alias integration issue is outside the
contract-count correction; the direct QMD-backed command in Run 3 succeeded.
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
jj --no-pager diff --from 99c45e8dec00f256b7fbd994c17ff84eceeaf051 --to 1b9b01f3d9b653a6208d3503cddc2ce03bb19ff6 -- crates/jj-store-http/src/contract
pnpm exec spec-validator search "/v1/operator/settings"
```

**Notes**

The exact base-to-head diff shows that hosted parity added
`/v1/operator/settings` to the required contract inventory without updating the
aggregate counts. The path is non-local by construction, so the existing 95
local paths remain unchanged while total and non-local expectations each
increase by one. Specification discovery resolves the route to the existing
JST-API-001/JST-API-011 hosted operator-settings contracts.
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
pnpm exec spec-validator doctor --json
pnpm view @lapismd/spec-validator version
pnpm dev:disk
```

**Notes**

Specification configuration, QMD native loading and the installed skill pass;
the repository already uses the latest Deno-free spec-validator 0.2.1. The disk
report showed 6.4 GiB free, below the repository's 30 GiB build safeguard, so a
new local Rust target was intentionally not started. Fresh hosted exact-head
Rust execution remains the product-test gate rather than bypassing that safety
boundary.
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

Local Node v26.13.1, pnpm 10.32.1 and spec-validator 0.2.1 on macOS ARM64;
hosted failure used Ubuntu 22.04, Rust native validation and PR #128 run
47005577944.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No production API, OpenAPI output, authorization, stored format, schema,
fixture or command change; only aggregate Rust test expectations and evidence.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Commit and push the correction, then follow replacement exact-head CI through
protected auto-merge.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: JST-API-001 and JST-API-011 already require the authenticated
  /v1/operator/settings route and its independent manage-configuration policy.
  This correction aligns the aggregate test inventory with that already
  implemented route; production contract generation and behavior do not change.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M27 remains In progress. This repair corrects one blocking contract
  inventory expectation only; Linux real-storage, additional providers,
  desktop delivery and visual approval remain independent gates.
```
<!-- /evidence-field -->
