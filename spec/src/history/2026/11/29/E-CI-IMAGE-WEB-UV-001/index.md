---
schema: 1
id: E-CI-IMAGE-WEB-UV-001
---

# E-CI-IMAGE-WEB-UV-001

<!-- evidence-field:id markdown -->
## Id

E-CI-IMAGE-WEB-UV-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M30
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-ARCH-005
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

- .github/workflows/publish-main-image.yml
- scripts/ci-workflows.test.mjs
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/contracts/architecture/31-ci-execution.md
- spec/src/current/progress/M30/index.md
- spec/src/history/2026/11/29/E-CI-IMAGE-WEB-UV-001/index.md
- spec/src/history/2026/11/29/E-CI-IMAGE-WEB-UV-001/SUMMARY.nav.md
- spec/src/history/2026/11/29/SUMMARY.nav.md
- spec/src/history/2026/11/29/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/ci-workflows.test.mjs#successful main builds publish bounded source and rolling image tags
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
GitHub Actions run 46226359804 job 141232280429 on c9f1b84452b09d6325439067cdafbdff4126ffbd
```

**Notes**

Exact-source admission passed. `pnpm web:build` completed its application bundle
and documentation reference generation, then `scripts/docs.mjs stage` failed
with `spawnSync uv ENOENT`. Architecture and index jobs were skipped, so no
partial image, manifest or signature was published.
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
node --test --test-name-pattern='successful main builds publish bounded source and rolling image tags' scripts/ci-workflows.test.mjs
```

**Notes**

The focused workflow regression failed 0/1 before the repair because no pinned
uv installer preceded `pnpm web:build`.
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
node --test --test-name-pattern='successful main builds publish bounded source and rolling image tags' scripts/ci-workflows.test.mjs
node --test scripts/ci-workflows.test.mjs
actionlint .github/workflows/publish-main-image.yml
pnpm test:governance
PATH=/tmp/jj-store-uv-0928.f37KOA/bin:$PATH JJ_STORE_BUILD_FREE_GIB=15 pnpm web:build
```

**Notes**

The focused regression passed 1/1 and the complete workflow-policy suite passed
9/9. Actionlint passed. Remote Docker governance passed 123/123 with Node
22.22.0, pnpm 10.32.1, JJ 0.45.1 and Git 2.55.0. The cold local web build used
temporary pinned uv 0.9.28, completed the 5,747-module application bundle and
locked MkDocs build, then staged `web/dist/help`. Existing Lightning CSS
`:global` warnings remained non-fatal and out of scope.
<!-- /run -->

<!-- run -->
### Run 4

```yaml
result: fail
failures: 2
hasNote: true
noteEncoding: markdown
```

```shell
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:validate
```

**Notes**

Progress correctly rejected a passing evidence record that still listed the
separate hosted publication action as an evidence gap. After that bookkeeping
was corrected, specification validation rejected the expanded M30 page at 406
lines. The evidence remains in M30's table and this record's explicit milestone
review without duplicating a six-line narrative beyond the 400-line limit.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm format:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:validate
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first
```

**Notes**

Formatting passed. Progress validated 187 tasks and 1,082 evidence records.
Specification validation passed 8 validators across 4,744 chapters and 212
requirements. Spec-first passed with two protected files mapped to two canonical
chapters.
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

Hosted Node 22.23.5; pinned uv 0.9.28; Rust toolchain 1.99.0.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No package, Cargo, archive, image-tag or manifest format changes. The web job
installs the existing pinned documentation environment runner before staging
Help.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Restore the main container web producer after a successful protected `main`
source check. The repair is limited to the missing pinned build prerequisite and
its regression; architecture publication, scanning, signing, attestations and
source/index admission stay unchanged.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Complete local checks, merge the protected repair, then verify the new source
and rolling multi-architecture image, signatures and attestations.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: JST-ARCH-005 still requires an exact-source web payload before either
  architecture can publish. The workflow now supplies pinned uv 0.9.28 because
  existing Help staging invokes its locked MkDocs environment.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress pending fresh protected CI and exact-source
  GHCR image qualification; other release and platform gaps remain separate.
```
<!-- /evidence-field -->
