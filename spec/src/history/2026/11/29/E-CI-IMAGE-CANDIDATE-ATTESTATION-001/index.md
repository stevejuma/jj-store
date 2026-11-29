---
schema: 1
id: E-CI-IMAGE-CANDIDATE-ATTESTATION-001
---

# E-CI-IMAGE-CANDIDATE-ATTESTATION-001

<!-- evidence-field:id markdown -->
## Id

E-CI-IMAGE-CANDIDATE-ATTESTATION-001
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

- .github/workflows/publish-main-image.yml
- .github/workflows/publish-release.yml
- scripts/image-workflows.test.mjs
- spec/src/current/governance/qualification-change-reviews.md
- spec/src/current/progress/M30/index.md
- spec/src/history/2026/11/29/E-CI-IMAGE-CANDIDATE-ATTESTATION-001/index.md
- spec/src/history/2026/11/29/E-CI-IMAGE-CANDIDATE-ATTESTATION-001/SUMMARY.nav.md
- spec/src/history/2026/11/29/SUMMARY.nav.md
- spec/src/history/2026/11/29/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/image-workflows.test.mjs#local candidates stay loadable while registry images retain attestations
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
GitHub Actions run 46233157349 for source 10a7b1737338d64e18b851fb760af14700d15082
```

**Notes**

Both amd64 and arm64 compiled the release server successfully, then the local
candidate build failed immediately because `--load` combined with SBOM
attestation produced a manifest list that Docker's local exporter cannot load.
The registry push, acceptance, scanning, signing and index jobs stayed blocked.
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
node --test scripts/image-workflows.test.mjs
```

**Notes**

The focused regression failed 0/1 before the repair because rolling-main and
qualified-release candidate builds did not explicitly disable provenance and
still requested SBOM attestations on their local `load` export.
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
pnpm check:architecture
pnpm test:governance
```

**Notes**

Architecture passed, but the concurrently launched governance lane correctly
refused to reuse the same remote validation lease. No governance test ran or
failed; the lane was rerun alone after the architecture container completed.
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
node --test scripts/image-workflows.test.mjs
node --test scripts/ci-workflows.test.mjs scripts/image-workflows.test.mjs
pnpm check:architecture
actionlint .github/workflows/publish-main-image.yml .github/workflows/publish-release.yml
pnpm test:governance
```

**Notes**

The exact regression passed 1/1 and the combined workflow-policy set passed
10/10. Remote architecture accepted 2,120 modules; actionlint passed both
workflows; the serialized remote governance lane passed 123/123.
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
JJ_STORE_VALIDATION_RUNTIME=native pnpm format:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:validate
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first
```

**Notes**

Formatting passed. Progress validated 187 tasks and 1,084 evidence records;
specification validation passed 8 validators across 4,748 chapters and 212
requirements. Spec-first mapped three protected files to the qualification
review chapter.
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

Failure reproduced with BuildKit 0.35.1 and pinned docker/build-push-action
`c3c9e263c25d99ce0380d002d59b67737d91b0dc`.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No package, archive, container, registry-tag, manifest or persisted format changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Keep disposable local candidate images loadable for acceptance and scanning;
retain provenance, SBOMs and signatures on every published architecture/index.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Pass protected hosted checks, merge the repair and qualify the resulting rolling
multi-architecture image and its immutable source tag.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: JST-ARCH-005 already requires qualified container provenance. The repair
  separates disposable local acceptance from the existing attested registry
  images without changing publication authority or artifact identity.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress until protected CI and the fresh signed
  multi-architecture rolling image pass.
```
<!-- /evidence-field -->
