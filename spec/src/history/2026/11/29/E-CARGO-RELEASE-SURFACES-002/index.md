---
schema: 1
id: E-CARGO-RELEASE-SURFACES-002
---

# E-CARGO-RELEASE-SURFACES-002

<!-- evidence-field:id markdown -->
## Id

E-CARGO-RELEASE-SURFACES-002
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

- spec/src/current/governance/spec-governance.md
- spec/src/current/progress/M30/index.md
- spec/src/history/2026/11/29/E-CARGO-RELEASE-SURFACES-002/index.md
- spec/src/history/2026/11/29/E-CARGO-RELEASE-SURFACES-002/SUMMARY.nav.md
- spec/src/history/2026/11/29/SUMMARY.nav.md
- spec/src/history/2026/11/29/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/release.test.mjs#coordinated release uses repository-owned Cargo package names
- scripts/release.test.mjs#GitHub release notes link native downloads and every Cargo package
- scripts/release.test.mjs#Cargo publication rejects a package name owned by another repository
- scripts/ci-selection.test.mjs#real read-index and model impacts preserve the agreed standard cohort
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
pnpm format:check
pnpm check:architecture
pnpm check:progress
pnpm spec:validate
pnpm spec:first
JJ_STORE_VALIDATION_RUNTIME=native pnpm format:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:validate
```

**Notes**

The default Docker wrapper could not request 8 CPUs from this 5-CPU host.
Supported native validation then found the rebased M30 table needed formatting
and the combined governance map had 401 lines. No product test failed. The two
document issues were repaired without changing the release contract.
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
node --test --test-name-pattern='coordinated release uses|GitHub release notes|Cargo publication rejects' scripts/release.test.mjs
node --test --test-name-pattern='real read-index and model impacts' scripts/ci-selection.test.mjs
node --test scripts/release.test.mjs scripts/governance.test.mjs
node scripts/check-boundaries.mjs
JJ_STORE_VALIDATION_RUNTIME=native pnpm format:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:architecture
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:validate
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first --base 5f3cf0ef0c48b66d04ff1aad03681432dc661704 --head @
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:governance
```

**Notes**

Exact release regressions passed 3/3 and CI selection passed 1/1. Wider
release/governance tests passed 38/38, boundaries 27/27, architecture 2,121
modules, progress 187 tasks/1,094 evidence records, all 8 spec validators,
spec-first 15 files/6 chapters, dependency intake 34/34 and governance 123/123.
Formatting and line-limit failures reran with zero failures.
<!-- /run -->

<!-- run -->
### Run 3

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
JJ_STORE_VALIDATION_RUNTIME=native pnpm release:check
```

**Notes**

The release gate passed 102/103. Its only failure is the macOS
`/private/var` alias assertion in unchanged `ci-jj-workspace` files; their
diff from current main is empty. Hosted Linux remains the required merge gate.
<!-- /run -->

<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Complete hosted checks on the rebased pull-request head.
- Merge and verify the qualified `v0.2.0` Cargo and GitHub publication.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

jj-store 0.2.0; Rust 1.99; Node 26.13.1; pnpm 10.32.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No format changed. The rebase retains the `jj-store-work` Cargo identity and
the version-bound GitHub, Cargo and container links from the preceding record.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Reconcile the Cargo/GitHub release surfaces with current main's image and
lightweight CI-selection evidence without weakening either release gate.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Push the rebased head, require hosted CI, merge, and verify public artifacts.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: The canonical governance map now preserves both the release-download
  evidence and current main's image and CI-selection evidence.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress until hosted publication and public verification.
```
<!-- /evidence-field -->
