---
schema: 1
id: E-CI-RELEASE-NOTES-VERSION-002
---

# E-CI-RELEASE-NOTES-VERSION-002

<!-- evidence-field:id markdown -->
## Id

E-CI-RELEASE-NOTES-VERSION-002
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-03
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M30
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-ARCH-005
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- scripts/release.test.mjs
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/contracts/architecture/32-version-pr-authentication.md
- spec/src/current/governance/qualification-change-reviews.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/release.test.mjs#GitHub release notes link native downloads and every
  Cargo package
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
GitHub Actions run 47018277425 tooling regression tests
```

**Notes**

The coordinated 0.3.0 candidate produces correct links, but the assertion hardcodes 0.2.0.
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
TMPDIR=/private/tmp node --test --test-name-pattern='GitHub release notes' scripts/release.test.mjs
```

**Notes**

Current main plus the source fix passes the exact target. It checks selected, 0.2.0, 0.3.0 and 1.2.3 versions.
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
TMPDIR=/private/tmp GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=commit.gpgsign GIT_CONFIG_VALUE_0=false node --test scripts/release.test.mjs scripts/ci*.test.mjs scripts/automation-governance.test.mjs scripts/conversations-npm.test.mjs scripts/version-pr-auth.test.mjs
```

**Notes**

104 tests pass. Command-only signing override avoids a locked 1Password agent in disposable Git fixture setup; canonical TMPDIR avoids macOS alias mismatch. No assertions or persistent configuration change.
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

Node 24.15.0; source main 0.2.0 and generated candidate 0.3.0.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No artifact, storage, API or publication identity change.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Persist the release-note version matrix in owning main source so generated Changesets candidates retain it. The bot regenerated #118 after #129 merged and replaced branch-only test edits, confirming the source fix must merge separately.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Merge the verified source follow-up, then qualify the regenerated release candidate on current main.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-ARCH-005 now explicitly requires current and future version
  coverage. Runtime note generation and public artifact contracts are unchanged.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress; source tests do not qualify a public release.

```
<!-- /evidence-field -->

