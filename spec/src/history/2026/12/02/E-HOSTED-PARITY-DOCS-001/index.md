---
schema: 1
id: E-HOSTED-PARITY-DOCS-001
---

# E-HOSTED-PARITY-DOCS-001

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-PARITY-DOCS-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M27
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-UI-022
- JST-API-011
- JST-SEC-009
- JST-DOC-001
- JST-DOC-002
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-02
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- docs/maintenance/coverage.json
- docs/site/cli/index.md
- docs/site/guides/settings.md
- docs/site/reference/configuration.md
- docs/site/reference/environment.md
- docs/site/reference/security.md
- docs/site/reference/transport.md
- docs/site/technical/architecture.md
- docs/site/technical/lifecycle.md
- spec/src/current/contracts/documentation/09-remote-agent-connections.md
- spec/src/current/progress/M27/index.md
- spec/src/history/2026/12/02/E-HOSTED-PARITY-DOCS-001/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/docs.test.mjs#source changes and new files invalidate an acknowledged topic
- scripts/docs.test.mjs#generated closure rejects broken anchors inline scripts and remote runtime assets
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: fail
failures: 1
```

```shell
gh run view 46990333233 --log-failed
```

**Notes**

The exact PR head `9dc08a28` rendered the specification and validated all book
links before the Pages build correctly rejected the stale `services`
documentation source fingerprint. The review check remained unchanged.
<!-- /run -->

<!-- run -->
### Run 2

```yaml
result: fail
failures: 2
```

```shell
pnpm docs:review services "<specific hosted-parity review>"
pnpm docs:review
```

**Notes**

Refreshing the first reported topic exposed the next stale `configuration`
topic, confirming that the parity source changes required a complete affected
topic audit rather than a single receipt update.
<!-- /run -->

<!-- run -->
### Run 3

```yaml
result: fail
failures: 5
```

```shell
pnpm exec prettier --check <nine changed documentation and review files>
```

**Notes**

The focused formatter reported five documentation or review files after the
manual and governed topic receipts were updated. It found no product behavior
failure.
<!-- /run -->

<!-- run -->
### Run 4

```yaml
result: pass
failures: 0
```

```shell
pnpm docs:review services "<specific hosted-parity review>"
pnpm docs:review configuration "<specific hosted-parity review>"
pnpm docs:review cli "<specific hosted-parity review>"
pnpm docs:review http "<specific hosted-parity review>"
pnpm docs:review application "<specific hosted-parity review>"
pnpm docs:review contracts "<specific hosted-parity review>"
pnpm docs:review
pnpm exec prettier --check <nine changed documentation and review files>
node scripts/docs.mjs render
```

**Notes**

All affected source fingerprints and topic-specific reviews passed. The focused
formatter accepted every changed file, nine Mermaid diagrams rendered without
network access and the documentation closed 145 files with valid links and
anchors.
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

jj-store 0.2.0; local Node 26.13.1; hosted Node 22.23.5; pnpm 10.32.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Documentation coverage fingerprints changed; no public API, server
configuration, repository, RustFS, R2 or backup format changed.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Document hosted Server and Agents Settings parity, independent operator roles,
local-only controls and bundled execution resources, then refresh every affected
documentation source fingerprint required by the Pages build.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Verify the replacement exact-head PR and Pages runs, then merge through normal
protections and qualify the published hosted image.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-DOC-001/002 now explicitly cover the hosted Server and Agents Settings surface, bundled resources, independent authority and retained LocalTrusted-only boundaries; product behavior remains unchanged.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M27 remains In progress; documentation qualification does not complete the independent image, deployment, platform, provider, storage or visual gates.
```
<!-- /evidence-field -->

