---
schema: 1
id: E-DEPENDENCY-PEER-CONTEXT-001
---

# E-DEPENDENCY-PEER-CONTEXT-001

<!-- evidence-field:id markdown -->
## Id

E-DEPENDENCY-PEER-CONTEXT-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M30
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-ARCH-005
- JST-GOV-004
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

- scripts/dependency-automation/workspace-catalog.mjs
- scripts/dependency-automation/registry-peer-context.mjs
- scripts/dependency-automation/workspace-peer-context.test.mjs
- scripts/fixtures/jj-store144-registry-intake.json.gz
- spec/src/current/contracts/architecture/32-version-pr-authentication.md
- spec/src/current/governance/01-specification-governance.md
- spec/src/current/progress/M30/SUMMARY.nav.md
- spec/src/current/progress/M30/dependency-intake.md
- spec/src/current/progress/M30/index.md
- spec/src/current/verification/public-distribution.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/dependency-automation/workspace-peer-context.test.mjs#real PR144 registry peer refresh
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
node --test scripts/dependency-automation/workspace-peer-context.test.mjs
```

**Notes**

Captured actual PR144 base 8da5925c4497de971d469e4d8555447a74615631 and candidate 087b17446daa6eaf0fe322457bb1a823e750c142. The compatible Core update fails with unrelated importer, first-party metadata or edge changed; three rejection cases pass.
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
node --test scripts/dependency-automation/workspace-peer-context.test.mjs
```

**Notes**

Four tests pass after retaining direct versions and all first-party peers while permitting third-party peer context refresh. Direct third-party version changes, additional first-party peers and unselected first-party metadata still reject.
<!-- /run -->
<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Full protected GitHub CI and current-source candidate regeneration/merge
  remain required.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

Node24.15.0; pnpm10.32.1; spec-validator0.2.1. Focused reproduction shares the existing registry-installed node_modules through an ignored workspace symlink; no source aliases or package substitutions.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Existing schema2 canonical intake, pnpm9 lockfile and captured public JSON/gzip fixture; no public API or persisted-data changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Repair the source-owned external registry intake verifier only. Runtime, source ownership, immutable first-party metadata, source ranges, registry integrity and all publication gates remain unchanged.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Push the source repair for hosted checks, merge only its exact green head, then allow ordinary coordinator reconciliation to regenerate PR144.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-ARCH-005 now explicitly permits third-party peer context refresh
  while retaining direct and every first-party identity; mapped governance and
  architecture topics record this boundary.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress; source verification does not prove candidate or
  main CI, native release, package publication or production deployment.

```
<!-- /evidence-field -->

