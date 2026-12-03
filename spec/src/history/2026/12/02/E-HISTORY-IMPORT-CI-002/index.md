---
schema: 1
id: E-HISTORY-IMPORT-CI-002
---

# E-HISTORY-IMPORT-CI-002

<!-- evidence-field:id markdown -->
## Id

E-HISTORY-IMPORT-CI-002
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M18.9
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-DOC-002
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-02
<!-- /evidence-field -->

<!-- evidence-field:revision markdown -->
## Revision

Enclosing Jujutsu change zzszxrru
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- docs/maintenance/coverage.json
- spec/src/current/progress/M18/history/M18.9/index.md
- spec/src/history/2026/12/02/E-HISTORY-IMPORT-CI-002/SUMMARY.nav.md
- spec/src/history/2026/12/02/E-HISTORY-IMPORT-CI-002/index.md
- spec/src/history/2026/12/02/SUMMARY.nav.md
- spec/src/history/2026/12/02/index.md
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
gh api --allow-escape-sequences repos/stevejuma/jj-store/actions/jobs/143856360917/logs
pnpm docs:review
```

**Notes**

The UI acceptance input producer built Vite assets and accepted reference generation, then failed the HTTP review fingerprint. The Rust inventory test is part of the reviewed HTTP source directory. The local review reproduced the same one-topic failure.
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
pnpm docs:review http "Verified that the integrated inventory explicitly requires all five LocalTrusted history paths alongside the passkey routes. The existing OpenAPI and HTTP manual still describe the same routes and bootstrap capability."
pnpm exec prettier --write docs/maintenance/coverage.json
pnpm docs:review
jj --no-pager diff --name-only --from 237c32ab8962 --to 37df704c4350 -- schemas/openapi.json 'glob:docs/site/reference/api/*.md'
node scripts/docs.mjs render
```

**Notes**

Only the HTTP review fingerprint and its explanation needed updating. OpenAPI and the generated HTTP pages match the previously verified feature head. The strict manual render passed for 145 files, including links, anchors and nine Mermaid diagrams.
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

JJ 0.45.1, pnpm 10.32.1, Node 26.13.1 locally and Node 22.23.5 on GitHub.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

HTTP review fingerprint, LocalTrusted v1 generated references and strict HTML manual.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Review the HTTP source receipt affected by the route inventory test. Full local Rust, browser and release suites are out of scope for the documentation review.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Confirm the application and Help inputs on hosted CI. Continue tracking cold installed-harness and real-RustFS acceptance under M18.9.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: JST-DOC-002 still requires fingerprint invalidation for all mapped
  source files. The review accepts the tested inventory with the same generated
  references and published behavior.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M18.9 remains In progress. The manual review does not qualify cold
  import or storage acceptance.

```
<!-- /evidence-field -->

