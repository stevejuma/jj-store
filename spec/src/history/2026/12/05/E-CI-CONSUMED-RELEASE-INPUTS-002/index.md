---
schema: 1
id: E-CI-CONSUMED-RELEASE-INPUTS-002
---

# E-CI-CONSUMED-RELEASE-INPUTS-002

<!-- evidence-field:id markdown -->
## Id

E-CI-CONSUMED-RELEASE-INPUTS-002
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

- spec/archive/sources.json
- spec/archive/2026-12-05/changesets/hosted-agent-history-import.source
- spec/src/current/governance/qualification-change-reviews.md
- spec/src/history/2026/12/05/E-CI-CONSUMED-RELEASE-INPUTS-002/index.md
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
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
PATH=/opt/homebrew/opt/node@24/bin:$PATH node scripts/check-progress.mjs
```

**Notes**

The exact protected progress check failed before the archive-map repair with
`missing evidence file: .changeset/hosted-agent-history-import.md`.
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
PATH=/opt/homebrew/opt/node@24/bin:$PATH node scripts/check-progress.mjs
PATH=/opt/homebrew/opt/node@24/bin:$PATH node --test --test-name-pattern='migration_preserves_original_evidence_tasks_requirements_and_byte_archives' scripts/spec/progress-regression.test.mjs
```

**Notes**

The protected check resolves the consumed note from the immutable archive map.
The targeted regression verifies all archived source digests, and the archived
bytes match the note on pre-release main at revision 3922bf0b.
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

jj-store 0.4.0 generated candidate 7226b095093a5330b1c68a0cf6fb6cc23581fb36;
Node 24.23.0; spec-validator 0.2.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Existing immutable .source archive and sources.json SHA-256 mapping; no package,
release, API or persisted-data format changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Preserve the consumed release note exactly through the established JST-GOV-004
archive mechanism. Do not restore the Changeset or create new release intent.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Pass protected checks, merge the timeout repair, then rerun the exact v0.4.0
release and complete publication before production deployment.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: JST-GOV-004 already requires consumed release inputs referenced by
  immutable evidence to remain byte-identical and digest-verifiable.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress until protected CI and the complete exact-source
  release publish every required artifact.
```
<!-- /evidence-field -->
