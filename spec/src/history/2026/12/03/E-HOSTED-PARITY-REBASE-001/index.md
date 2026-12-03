---
schema: 1
id: E-HOSTED-PARITY-REBASE-001
---

# E-HOSTED-PARITY-REBASE-001

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-PARITY-REBASE-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M27
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-DOC-002
- JST-DOC-004
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-03
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- docs/maintenance/coverage.json
- docs/site/reference/api/installation.md
- docs/site/reference/api/operator.md
- docs/site/reference/api/types.md
- docs/site/reference/http-api.md
- mkdocs.yml
- scripts/docs/references.mjs
- scripts/docs.test.mjs
- spec/src/current/contracts/documentation/09-remote-agent-connections.md
- spec/src/current/governance/19-application-documentation-governance.md
- spec/src/current/progress/M27/index.md
- spec/src/history/2026/12/03/E-HOSTED-PARITY-REBASE-001/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/docs.test.mjs#HTTP references keep operator routes in their own bounded page
- scripts/docs.test.mjs#generated closure rejects broken anchors inline scripts and remote runtime assets
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: pass
failures: 0
```

```shell
pnpm docs:review services "<combined history and hosted parity review>"
pnpm docs:review configuration "<combined passkey, history and hosted parity review>"
pnpm docs:review http "<combined passkey, history and hosted parity review>"
pnpm docs:review application "<combined UI, capture and hosted parity review>"
pnpm docs:review contracts "<combined passkey, history and hosted parity review>"
pnpm exec prettier --check docs/maintenance/coverage.json
jj squash --from @ --into uoxyqwps --use-destination-message
```

**Notes**

Five two-sided coverage conflicts retained the merged passkey/history-import
reviews and the hosted Server/Agents reviews. The repository-owned review
command regenerated each fingerprint from the combined rebased source tree.
The resolution squashed into the hosted documentation change and left the full
six-change branch conflict-free on current main `b4213194`.
<!-- /run -->

<!-- run -->
### Run 2

```yaml
result: fail
failures: 1
```

```shell
gh run view 46996886391 --job 143879128849 --log-failed
```

**Notes**

Exact pre-rebase PR head `1286444f` built the corrected 256-entry application
manifest, then rejected stale generated `reference/api/installation.md`. The
generator had already compared every CLI/default reference before reaching the
first OpenAPI page.
<!-- /run -->

<!-- run -->
### Run 3

```yaml
result: pass
failures: 0
```

```shell
pnpm docs:test
```

**Notes**

All eight existing documentation regressions and the Rust-backed production
configuration example passed in the repository validation container. The
container supplied the exact-source `docs_reference` build without overriding
the host's 30-GiB free-space safeguard.
<!-- /run -->

<!-- run -->
### Run 4

```yaml
result: fail
failures: 1
```

```shell
pnpm docs:check
```

**Notes**

Exact generated-reference comparison and the strict MkDocs build passed, then
the bounded closure rejected `reference/api/installation/index.html` above the
unchanged 8-MiB per-asset limit. The newly added operator settings contracts had
made the combined installation/operator page too large; no bound was relaxed.
<!-- /run -->

<!-- run -->
### Run 5

```yaml
result: fail
failures: 1
```

```shell
node --test scripts/docs.test.mjs
```

**Notes**

The first nine-test run exposed an inaccurate collaboration fixture using the
plural path `agents`, which the unchanged classifier does not match. Correcting
that test input to the existing singular `agent` segment preserved production
classification and every assertion.
<!-- /run -->

<!-- run -->
### Run 6

```yaml
result: pass
failures: 0
```

```shell
node --test scripts/docs.test.mjs
```

**Notes**

All nine focused documentation tests passed, including the new operator-page
classification regression and existing bounded-closure negative cases.
<!-- /run -->

<!-- run -->
### Run 7

```yaml
result: fail
failures: 1
```

```shell
pnpm docs:check
```

**Notes**

The first split build rejected the generated operator page because strict
MkDocs navigation did not yet list it. Adding the page beside Installation and
device retained complete indexed navigation; strict mode stayed unchanged.
<!-- /run -->

<!-- run -->
### Run 8

```yaml
result: pass
failures: 0
```

```shell
pnpm docs:check
```

**Notes**

The exact Rust/CLI/OpenAPI generator comparison, all documentation reviews,
nine offline Mermaid diagrams, strict MkDocs navigation and the bounded link
and anchor closure passed. The final Help closure contains 146 files and
27,672,591 bytes; installation and operator contracts occupy separate pages
inside the unchanged per-file and aggregate bounds.
<!-- /run -->

<!-- run -->
### Run 9

```yaml
result: fail
failures: 1
```

```shell
pnpm spec:validate
pnpm spec:first
JJ_STORE_CHECK_BASE=<mistyped full main object> JJ_STORE_CHECK_REVISION=@ pnpm check:progress
```

**Notes**

Specification validation accepted 4,840 chapters and 213 requirements, and
spec-first mapped six protected files to two canonical chapters. The chained
progress invocation then stopped before validation because its manually entered
full base object did not exist. This was a command argument error, not a
specification or product finding.
<!-- /run -->

<!-- run -->
### Run 10

```yaml
result: pass
failures: 0
```

```shell
JJ_STORE_CHECK_BASE=b42131948c696c24f8aab99899c057fa922a888b JJ_STORE_CHECK_REVISION=@ pnpm check:progress
```

**Notes**

The exact current-main-to-working-copy range accepted 191 tasks and 1,123
evidence records with this new immutable review included.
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

jj-store 0.2.0; local Node 26.13.1; validation Node 22.22.0; pnpm 10.32.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Documentation navigation adds one generated operator page while Help manifest
version 1 and its 512-file, 8-MiB-per-file and 32-MiB-total bounds remain
unchanged. No public HTTP, authorization, configuration, repository, RustFS, R2
or backup format changed.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Resolve PR #128 against current main without dropping merged passkey or history
documentation, refresh the exact OpenAPI projection, and keep the complete
generated Help closure within its existing admission bounds by separating
operator settings/access from installation/device reference content.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Run the final specification and exact-range progress gates, push the rebased
head, follow hosted CI and merge through normal protection before image and live
deployment qualification.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-DOC-002/004 now explicitly keep generated operator and installation routes on separate indexed pages while preserving exact source comparison and unchanged bounded Help admission.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M27 remains In progress; conflict resolution and bounded documentation repair do not complete exact-head CI, image publication, live deployment, platform, provider, storage, desktop-delivery or visual gates.
```
<!-- /evidence-field -->
