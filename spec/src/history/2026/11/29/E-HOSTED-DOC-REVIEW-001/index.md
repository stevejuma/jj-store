---
schema: 1
id: E-HOSTED-DOC-REVIEW-001
---

# E-HOSTED-DOC-REVIEW-001

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-DOC-REVIEW-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M8a.12
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-DOC-002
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

- docs/maintenance/coverage.json
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/docs.test.mjs#source changes and new files invalidate an acknowledged topic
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
gh run view 46347708381 --repo stevejuma/jj-store --log-failed
```

**Notes**

The exact source head `f7b916ceb246bc1217e214c5b55d02eb4e7480b6`
rendered the specification and passed 131,791 local link checks, then failed
the documentation source-review gate because the configuration fingerprint did
not cover the final hosted installation source.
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
pnpm docs:review configuration "Reviewed hosted installation, persistent embedded RustFS state, public-origin initialization, and reverse-proxy TLS ownership across the configuration, environment, installation, lifecycle, and hosted deployment pages."
node scripts/docs.mjs review
```

**Notes**

The repository-owned review command records the precise hosted source coverage.
The exact gate that failed in GitHub Pages then exits successfully.
<!-- /run -->

<!-- run -->
### Run 3

```yaml
result: fail
failures: 4
hasNote: true
noteEncoding: markdown
```

```shell
pnpm docs:check
pnpm check:progress
```

**Notes**

Launching the two remote validation lanes in parallel caused two lease-name
collisions. The first serial progress run then rejected the evidence record's
implementation function as an unnamed test, and an immediate retry overlapped
the still-finishing documentation run. The runner diagnostics stayed intact;
the evidence now names the owning Node test and the remote lanes run serially.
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
node --test --test-name-pattern='source changes and new files invalidate an acknowledged topic' scripts/docs.test.mjs
pnpm docs:check
pnpm check:progress
pnpm spec:validate --only governance,summary,fileLimits,verification
pnpm exec spec-validator doctor --json
pnpm exec prettier --check docs/maintenance/coverage.json spec/src/current/progress/M8a/index.md spec/src/history/2026/11/29/E-HOSTED-DOC-REVIEW-001/index.md spec/src/history/2026/11/29/E-HOSTED-DOC-REVIEW-001/SUMMARY.nav.md spec/src/history/2026/11/29/SUMMARY.nav.md spec/src/history/2026/11/29/index.md
```

**Notes**

The exact Node regression passes 1/1. Remote documentation run
`jj-store-validation-a509a744-1354-4438-a4af-925151ca1ebf` renders 9 diagrams
and validates 145 files, links and anchors. Progress passes with 190 tasks and
1,100 evidence records. Four focused spec validators accept 4,782 chapters and
213 requirements; doctor passes with its existing repository-script warning,
and all changed files use Prettier formatting.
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

jj-store 0.2.0; local Node.js 26.13.1; validation Node.js 22.22.0;
GitHub Actions run 46347708381.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

The documentation coverage schema and product formats are unchanged; only the
review explanation and source fingerprint advance.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

This correction covers the hosted configuration documentation source review.
It does not change runtime behavior or qualify the pending arm64 image gate.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Push the correction and retain M8a.12 In progress until image publication and
cold arm64 acceptance succeed on the exact merged head.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: JST-DOC-002 already requires source fingerprints and topic-specific review; this correction supplies the missing final hosted configuration fingerprint without changing that contract.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M8a.12 remains In progress with the same arm64 publication and cold persistent-volume acceptance gate.

```
<!-- /evidence-field -->
