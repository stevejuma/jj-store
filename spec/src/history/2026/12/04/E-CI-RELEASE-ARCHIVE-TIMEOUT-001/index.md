---
schema: 1
id: E-CI-RELEASE-ARCHIVE-TIMEOUT-001
---

# E-CI-RELEASE-ARCHIVE-TIMEOUT-001

<!-- evidence-field:id markdown -->
## Id

E-CI-RELEASE-ARCHIVE-TIMEOUT-001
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

2026-12-04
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
- spec/src/current/verification/public-distribution.md
- spec/src/current/progress/M30/index.md
- spec/src/history/2026/12/04/E-CI-RELEASE-ARCHIVE-TIMEOUT-001/index.md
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
failures: 2
hasNote: true
noteEncoding: markdown
```

```shell
GitHub Actions run 47113185880 archive matrix on 015d6784b3d00ed26f57c58d8f6646bceb3bb4af
```

**Notes**

The 120-minute ceiling canceled macOS Intel during its embedded RustFS build
after the main binaries alone took 103 minutes. macOS ARM was still compiling
embedded RustFS when the failed matrix canceled it. Both Linux archives passed;
package, image, crate and GitHub publication jobs remained blocked.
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
node --test --test-name-pattern='manual and release qualification pin one source and require every lane' scripts/ci-workflows.test.mjs
```

**Notes**

The exact policy test failed 0/1 before the workflow repair with `120 !== 240`.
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
node --test --test-name-pattern='manual and release qualification pin one source and require every lane' scripts/ci-workflows.test.mjs
node --test scripts/ci-workflows.test.mjs
actionlint .github/workflows/publish-release.yml
```

**Notes**

The exact regression passed 1/1, the complete parsed workflow-policy suite
passed 9/9, and actionlint accepted the release workflow after the archive
ceiling changed to 240 minutes.
<!-- /run -->

<!-- run -->
### Run 4

```yaml
result: fail
failures: 38
hasNote: true
noteEncoding: markdown
```

```shell
pnpm exec spec-validator check --json
```

**Notes**

The complete validator reached its unchanged remote Storybook surface and
reported 38 failures across 20 files in four shards (1,020 passed, 2 skipped).
This workflow/spec-only change touches no product, fixture or Storybook source;
the exact timeout regression, complete workflow suite, architecture audit,
formatting, progress, static specification and spec-first gates pass. The broad
Storybook failures remain separate existing-surface follow-up work and are not
weakened or repaired in this release-timeout change.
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

jj-store 0.3.0 source; GitHub Actions archive ceiling 240 minutes.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No package, archive, container, manifest, API or persisted-data format changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Extend only the four-platform qualified archive job ceiling. Source admission,
matrix contents, compilation commands, artifact assertions and publication
dependencies remain unchanged.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Pass protected checks, merge the repair, then rerun and complete the immutable
versioned release.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-ARCH-005 now records the four-hour qualified archive ceiling and
  its fail-closed publication effect.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress until protected CI and a complete exact-source
  release produce every native bundle, crate, image and GitHub asset.
```
<!-- /evidence-field -->
