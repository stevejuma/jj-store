---
schema: 1
id: E-CI-RUSTFS-IMAGE-CACHE-001
---

# E-CI-RUSTFS-IMAGE-CACHE-001

<!-- evidence-field:id markdown -->
## Id

E-CI-RUSTFS-IMAGE-CACHE-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M30
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-ARCH-005
- JST-GOV-003
- JST-GOV-007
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

- .github/workflows/publish-main-image.yml
- scripts/image-workflows.test.mjs
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/contracts/architecture/31-ci-execution.md
- spec/src/current/governance/06-verification-scope.md
- spec/src/current/progress/M30/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/image-workflows.test.mjs#main image reuses only the exact checksum-verified RustFS runtime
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
node --test --test-name-pattern='main image reuses only' scripts/image-workflows.test.mjs
```

**Notes**

The exact case failed 0/1 against the original workflow, which always compiled
RustFS and had no artifact identity or checksum admission step.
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
node --test --test-name-pattern='main image reuses only' scripts/image-workflows.test.mjs
actionlint .github/workflows/publish-main-image.yml
```

**Notes**

The exact case passed 1/1 and the changed workflow passed actionlint. The test
executes the actual workflow step against a disposable fixture with a stub
compiler: it builds on a miss, reuses matching bytes on an exact hit, and
rebuilds a corrupt payload. It verifies container acceptance still follows
both paths. No local result is a hosted image, registry or timing observation.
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
TMPDIR=/private/tmp node --test --test-reporter=dot scripts/image-workflows.test.mjs scripts/ci*.test.mjs scripts/validation.test.mjs scripts/release.test.mjs scripts/automation-governance.test.mjs
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:architecture
```

**Notes**

All 115 image workflow, CI, validation and release regressions passed, and the
architecture audit passed for 2,143 modules. This covers the shared image-workflow
test family while retaining its native publication and release assertions.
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

Node 24.15.0, workflow Rust 1.99.0 and protoc 3.36.2.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Private `embedded-rustfs-v1` exact-cache namespace with an executable and
SHA-256 receipt. Published image and release formats remain unchanged.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

The canonical main publisher caches only the standalone embedded runtime for
the exact tracked runtime tree, architecture, compiler, runner and build recipe.
It verifies the executable checksum and rebuilds from locked source after a
miss or invalid payload. Container acceptance, signing and publication retain
their existing gates. Qualified release workflows are outside this change.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Observe a cold and warm hosted development-image run before claiming a timing
improvement. Complete public release qualification remains independent.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: The architecture and verification-scope chapters define exact cache admission and keep native container acceptance mandatory for every candidate.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains in progress. The local workflow test establishes cache admission and rebuild behavior, while hosted hit timing and release qualification remain open.

```
<!-- /evidence-field -->

