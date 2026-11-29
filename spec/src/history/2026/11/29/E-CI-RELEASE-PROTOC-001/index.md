---
schema: 1
id: E-CI-RELEASE-PROTOC-001
---

# E-CI-RELEASE-PROTOC-001

<!-- evidence-field:id markdown -->
## Id

E-CI-RELEASE-PROTOC-001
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

- .github/workflows/publish-release.yml
- scripts/ci-workflows.test.mjs
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/governance/qualification-change-reviews.md
- spec/src/current/progress/M30/index.md
- spec/src/history/2026/11/29/E-CI-RELEASE-PROTOC-001/index.md
- spec/src/history/2026/11/29/E-CI-RELEASE-PROTOC-001/SUMMARY.nav.md
- spec/src/history/2026/11/29/SUMMARY.nav.md
- spec/src/history/2026/11/29/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/ci-workflows.test.mjs#manual and release qualification pin one source and require every lane
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: fail
failures: 3
hasNote: true
noteEncoding: markdown
```

```shell
GitHub Actions run 46223957384 archive jobs on c9f1b84452b09d6325439067cdafbdff4126ffbd
```

**Notes**

Linux amd64, Linux arm64 and macOS arm64 compiled the main release binaries,
then embedded RustFS stopped in Pulsar's build script because `protoc` was not
installed. Package, image and publication jobs correctly remained blocked.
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
node --test --test-name-pattern='qualified release archives install protoc before compiling embedded RustFS' scripts/ci-workflows.test.mjs
```

**Notes**

The focused regression failed 0/1 before the workflow repair because the
archive matrix did not install a protocol compiler before its RustFS build.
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
node --test --test-name-pattern='qualified release archives install protoc before compiling embedded RustFS' scripts/ci-workflows.test.mjs
```

**Notes**

The regression passed 1/1 after every archive platform received the pinned
cross-platform installer and an explicit version report before compilation.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm format:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first
```

**Notes**

Formatting correctly rejected the widened M30 evidence table before Prettier
updated it. Spec-first correctly required the mapped governance review for the
protected workflow test; both bookkeeping failures were repaired directly.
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
node --test scripts/ci-workflows.test.mjs
actionlint .github/workflows/publish-release.yml
pnpm test:governance
JJ_STORE_VALIDATION_RUNTIME=native pnpm format:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:validate
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first
```

**Notes**

The complete workflow-policy suite passed 10/10, actionlint passed and remote
Docker governance passed 123/123. Formatting passed. Progress validated 187
tasks and 1,083 evidence records; specification validation passed 8 validators
across 4,746 chapters and 212 requirements. Spec-first mapped two protected
files to the architecture and governance chapters.
<!-- /run -->

<!-- run -->
### Run 6

```yaml
result: fail
failures: 2
hasNote: true
noteEncoding: markdown
```

```shell
pnpm check:architecture
pnpm spec:search -- "JST-ARCH-005"
```

**Notes**

The first folded regression remained one counted line over the 500-line test
limit. The package script already supplies the search subcommand, so the extra
pnpm argument separator reached spec-validator as an unsupported argument. The
declaration was tightened without dropping order coverage, and the search was
rerun through the same package task without the separator.
<!-- /run -->

<!-- run -->
### Run 7

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
node --test --test-name-pattern='manual and release qualification pin one source and require every lane' scripts/ci-workflows.test.mjs
node --test scripts/ci-workflows.test.mjs
pnpm check:architecture
actionlint .github/workflows/publish-release.yml
pnpm spec:search "JST-ARCH-005"
pnpm exec spec-validator doctor --json
```

**Notes**

The folded regression passed 1/1, the complete workflow-policy file passed 9/9,
the remote architecture lane accepted 2,119 modules, and actionlint passed. QMD
returned the JST-ARCH-005 owning chapter and review, while doctor passed config,
QMD native loading and required specification files; its pre-existing script
alias warning remains informational.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm format:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:validate
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first
```

**Notes**

Formatting passed. Progress validated 187 tasks and 1,083 evidence records;
specification validation passed 8 validators across 4,746 chapters and 212
requirements. Spec-first mapped both protected files to their two canonical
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

Pinned protoc 3.36.2 through the repository's existing pinned installer action.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No package, archive, container, image-tag, manifest or persisted format changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Supply the compiler already required by Pulsar to all four qualified native
archive lanes without changing source admission, qualification or publication.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Pass protected hosted checks, merge the repair, then rerun exact-source release
and image qualification.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-ARCH-005 now names the pinned protocol compiler in every qualified
  native archive lane as well as the existing embedded-runtime producer.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress until protected CI, the complete fresh release
  qualification and the exact-source signed image all pass.
```
<!-- /evidence-field -->
