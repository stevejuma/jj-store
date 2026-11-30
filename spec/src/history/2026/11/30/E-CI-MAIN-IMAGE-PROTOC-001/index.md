---
schema: 1
id: E-CI-MAIN-IMAGE-PROTOC-001
---

# E-CI-MAIN-IMAGE-PROTOC-001

<!-- evidence-field:id markdown -->
## Id

E-CI-MAIN-IMAGE-PROTOC-001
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

2026-11-30
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- .github/workflows/publish-main-image.yml
- scripts/image-workflows.test.mjs
- spec/src/current/contracts/architecture/31-ci-execution.md
- spec/src/current/governance/qualification-change-reviews.md
- spec/src/current/progress/M30/index.md
- spec/src/current/progress/M30/history/M30/index.md
- spec/src/history/2026/11/30/E-CI-MAIN-IMAGE-PROTOC-001/index.md
- spec/src/history/2026/11/30/E-CI-MAIN-IMAGE-PROTOC-001/SUMMARY.nav.md
- spec/src/history/2026/11/30/SUMMARY.nav.md
- spec/src/history/2026/11/30/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/image-workflows.test.mjs#main image installs protoc before the embedded runtime build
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
GitHub Actions run 46483027919 architecture jobs on 133810a70ec1ba3f8c160986b038dc8183c4028a
```

**Notes**

Linux amd64 and arm64 both compiled the jj-store server, then embedded RustFS
stopped in Pulsar's build script because `protoc` was absent. Candidate image,
registry push, per-architecture signature and multi-architecture index steps
were all skipped, so production remained on the legacy image.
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
node --test --test-name-pattern='main image installs protoc before the embedded runtime build' scripts/image-workflows.test.mjs
```

**Notes**

The focused regression failed 0/1 before the workflow repair because neither
architecture installed and reported the protocol compiler before its embedded
RustFS build.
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
node --test --test-name-pattern='main image installs protoc before the embedded runtime build' scripts/image-workflows.test.mjs
actionlint .github/workflows/publish-main-image.yml
pnpm exec prettier --check .github/workflows/publish-main-image.yml scripts/image-workflows.test.mjs
```

**Notes**

The exact regression passed 1/1 after both architecture lanes received the
existing checksum-pinned installer for protoc 3.36.2 and a version report.
Actionlint and formatting passed.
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
node --test scripts/image-workflows.test.mjs
```

**Notes**

The wider six-test policy file passed the new compiler order plus three existing
tests and reproduced two unrelated stale assertions already present on merged
main: the D-Bus test expects the superseded Debian stage and the registry-path
test expects the superseded `/var/lib/jj-store/registry` fixture. This focused
release unblocker does not loosen or repair those separate assertions.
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
pnpm progress:history
pnpm test:release
pnpm docs:check
pnpm format:check
pnpm check:progress
pnpm spec:validate
pnpm spec:first
pnpm check:architecture
```

**Notes**

Release policy passed 104/104. The documentation closure passed 145 files and
all links/anchors; formatting passed. Progress validated 190 tasks and 1,110
evidence records, specification validation passed 8 validators across 4,806
chapters and 213 requirements, spec-first mapped both protected files to two
canonical chapters, and architecture accepted 2,124 modules. Progress history
completed for 190 tasks; repository-wide formatting drift in older generated
pages was excluded from this narrow change while the direct M30 and day indexes
were retained.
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

Rust 1.99.0; protoc 3.36.2; Node 22.22.0; GitHub-hosted Ubuntu 22.04 amd64 and
arm64 runners.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No image, manifest, package, Cargo, registry, signing or backup format changes.
The development publisher supplies an existing compile-time dependency before
building the unchanged embedded RustFS payload.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Restore both source-bound development-image architecture producers after the
merged hosted RustFS image first exercised Pulsar in this workflow. Source
admission, candidate acceptance, advisory scanning, registry identity,
attestations, signatures and index publication remain unchanged.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Merge the protected repair, verify the new signed multi-architecture source
image, then resume the offline R2-to-RustFS production migration and record its
independent recovery and browser acceptance.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: JST-ARCH-005 already requires both source-bound Linux architecture
  payloads before publication. The workflow now provides protoc 3.36.2 because
  the existing Pulsar dependency generates Rust bindings during compilation.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress pending fresh protected CI, signed GHCR image
  publication, production recovery acceptance and its other release gates.
```
<!-- /evidence-field -->
