---
schema: 1
id: E-CI-IMAGE-STATE-DIR-002
---

# E-CI-IMAGE-STATE-DIR-002

<!-- evidence-field:id markdown -->
## Id

E-CI-IMAGE-STATE-DIR-002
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

- scripts/container-acceptance.py
- scripts/image-workflows.test.mjs
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/governance/spec-governance.md
- spec/src/current/progress/M30/index.md
- spec/src/history/2026/11/29/E-CI-IMAGE-STATE-DIR-002/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/image-workflows.test.mjs#container acceptance initializes an absent registry below the writable volume root
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: fail
failures: 2
hasNote: true
noteEncoding: markdown
```

```shell
GitHub Actions run 46270940475, amd64 and arm64 architecture jobs
```

**Notes**

Both candidate images built, then acceptance failed before scan, push, signing
or index promotion because `registry init` selected the already-existing mounted
volume root. The CLI correctly rejected that path as existing state.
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
node --test --test-name-pattern='container acceptance initializes an absent registry' scripts/image-workflows.test.mjs
```

**Notes**

The new exact regression failed 0/1 because the fixture had no separate absent
registry child and still configured installation/catalog at the volume root.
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
node --test --test-name-pattern='container acceptance initializes an absent registry' scripts/image-workflows.test.mjs
```

**Notes**

The exact regression passed 1/1. Acceptance now prepares the writable mount root,
initializes its absent `registry/` child, and binds installation/catalog to it.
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
python3 -m py_compile scripts/container-acceptance.py
node --test scripts/image-workflows.test.mjs scripts/release.test.mjs
pnpm release:check
```

**Notes**

Python syntax passed, image/release regressions passed 9/9, and the complete
release gate passed 98/98 plus all 28 Cargo package containment checks. The
report is `.local/validation/runs/jj-store-validation-28098647-2258-4d42-a7df-770e4f9f3705`.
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
pnpm format:check
pnpm check:progress
pnpm spec:validate
pnpm spec:first
pnpm test:governance
```

**Notes**

Formatting passed; progress validated 187 tasks and 1089 evidence records;
specification validation passed 8 validators, 4758 chapters and 212
requirements; spec-first covered 2 protected files and 2 canonical chapters;
dependency intake passed 34/34 and repository governance passed 123/123.
<!-- /run -->

<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Pass the specification gates and hosted pull-request checks.
- Merge and verify both architectures, scan, push, signing and index promotion.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

jj-store 0.2.0; Python 3.12; Node 26.13.1; pnpm 10.32.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

The disposable acceptance fixture uses `/var/lib/jj-store/registry` for the
private registry identity and catalog. Image, API and persisted formats are
unchanged.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Keep the mounted configuration root writable by numeric UID 65532 while leaving
the authoritative registry child absent until explicit initialization in both
main-image and qualified-release acceptance.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Complete hosted acceptance and publish the short-source plus `main` tags from
the repaired exact main source.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-ARCH-005 now explicitly places absent registry state below the
  writable volume root; distribution authority and formats remain unchanged.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress until hosted image acceptance, publication and
  the first qualified Cargo/GitHub release complete.

```
<!-- /evidence-field -->

