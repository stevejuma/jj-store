---
schema: 1
id: E-CI-CONSUMED-RELEASE-INPUTS-001
---

# E-CI-CONSUMED-RELEASE-INPUTS-001

<!-- evidence-field:id markdown -->
## Id

E-CI-CONSUMED-RELEASE-INPUTS-001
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

- JST-GOV-004
- JST-ARCH-005
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- spec/archive/sources.json
- spec/archive/2026-12-03/changesets/shared-dependency-adoption.source
- spec/archive/2026-12-03/changesets/cool-dingos-host.source
- spec/archive/2026-12-03/changesets/verified-r2-restore.source
- spec/archive/2026-12-03/changesets/local-agent-history-import.source
- spec/archive/2026-12-03/changesets/hosted-agent-settings-parity.source
- spec/src/current/governance/qualification-change-reviews.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/spec/progress-regression.test.mjs#migration_preserves_original_evidence_tasks_requirements_and_byte_archives
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: fail
failures: 5
hasNote: true
noteEncoding: markdown

```

```shell
node scripts/check-progress.mjs
```

**Notes**

Fresh empty working copy on the generated 0.3.0 candidate 6f341773 reports five missing evidence files after Changesets consumed the referenced notes.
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
node scripts/check-progress.mjs
```

**Notes**

Fresh empty working copy on the disposable combined candidate/archive projection validates 191 tasks and 1130 evidence records. All five missing input references resolve through the existing archive map; immutable archive digests also validate.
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
TMPDIR=/private/tmp GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=commit.gpgsign GIT_CONFIG_VALUE_0=false node --test scripts/spec/progress-regression.test.mjs
```

**Notes**

8 tests pass. A separate byte comparison verifies all five archive files equal the still-present original notes and each recorded SHA-256 digest.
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

Node 24.15.0; current 0.2.0 source and generated 0.3.0 candidate.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Existing immutable .source archive and sources.json SHA-256 mapping; original evidence payloads and results unchanged.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Documentation/data-only preservation required by JST-GOV-004 before release-note deletion. No product code, version recipe, manifest, gate or runtime behavior changes.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Merge this archive data before the version candidate; retain final-head protected qualification.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: JST-GOV-004 already requires consumed release inputs to remain
  byte-identical and digest-verifiable. This records the five current inputs
  through the existing mechanism.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress; archive integrity cannot qualify a product release.

```
<!-- /evidence-field -->

