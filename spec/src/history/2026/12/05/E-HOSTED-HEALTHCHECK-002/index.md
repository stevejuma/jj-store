---
schema: 1
id: E-HOSTED-HEALTHCHECK-002
---

# E-HOSTED-HEALTHCHECK-002

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-HEALTHCHECK-002
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M8a.12
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-COMPAT-003
- JST-COMPAT-005
- JST-CLI-004
- JST-DOC-002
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

- docs/maintenance/coverage.json
- spec/src/current/contracts/documentation/02-requirements.md
- spec/src/current/verification/doc.md
- spec/src/history/2026/12/05/E-HOSTED-HEALTHCHECK-002/index.md
- spec/src/history/2026/12/05/E-HOSTED-HEALTHCHECK-002/SUMMARY.nav.md
- spec/src/history/2026/12/05/SUMMARY.nav.md
- spec/src/history/2026/12/05/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/release.test.mjs#container images retain the paired embedded RustFS runtime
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
pnpm docs:check
```

**Notes**

The local documentation lane stopped before its source-review boundary because
the governed build-storage preflight found 2.5 GiB free against the required
30 GiB minimum. No live target or unrelated cache was removed to bypass that
policy; the pushed hosted lane remains the qualifying cold documentation check.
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
pnpm docs:review cli "Reviewed the private hosted image health probe. It is intentionally hidden from public CLI documentation and does not expand the supported user command surface."
node scripts/docs.mjs review
pnpm exec prettier --check docs/maintenance/coverage.json spec/src/history/2026/12/05/E-HOSTED-HEALTHCHECK-001/index.md
node --test --test-name-pattern='container images retain the paired embedded RustFS runtime' scripts/release.test.mjs
python3 -m py_compile scripts/container-acceptance.py
```

**Notes**

The governed CLI source-to-page review, focused image metadata regression,
container harness compilation and formatting all passed. The probe is an
image-private hidden subcommand, so the public CLI pages remain accurate.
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
pnpm exec spec-validator doctor --json
pnpm exec spec-validator search "documentation source review fingerprint" --no-color
pnpm check:progress
pnpm spec:first
pnpm spec:validate
```

**Notes**

Doctor confirmed spec-validator 0.2.1 and QMD were healthy. Search located
JST-DOC-002, progress passed for 192 tasks and 1,148 evidence records,
spec-first passed for one protected file and one canonical chapter, and all
eight static validators passed across 4,896 chapters and 213 requirements.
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
pnpm docs:review cli 'Reviewed the hidden container health probe together with the hosted preview cleanup. Public command syntax, installation and working guides remain accurate.'
pnpm docs:review
node --test --test-name-pattern='container images retain the paired embedded RustFS runtime' scripts/release.test.mjs
python3 -m py_compile scripts/container-acceptance.py
```

**Notes**

Rebased on canonical main `69dad6e0`. Retained the RustFS cache and hosted
health acceptance in the distribution chapter, both CLI verification entries,
and all dated evidence links. Refreshed the combined CLI source fingerprint.
The exact container metadata regression passed 1/1 and the acceptance harness
compiled. Actual cold container acceptance remains a hosted image gate.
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

jj-store 0.4.0 on healthcheck source ae3ad72ca301; Rust contract 1.99;
Node 24.15.0; spec-validator 0.2.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Documentation source fingerprints only. No image, repository, object, WAL,
receipt, API, credential or session format changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Correct E-HOSTED-HEALTHCHECK-001's missing CLI documentation review without
altering its recorded results. The hidden health probe remains outside the
public CLI surface, and live Coolify deployment stays outside this source slice.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Push the correction, qualify its hosted checks, and retain candidate-image
acceptance as a deployment gate on the exact merged main source.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-DOC-002 now distinguishes registered public commands from reviewed
  image-private commands so the hidden health probe remains outside the public
  CLI reference while still invalidating mapped review evidence.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M8a.12 remains In progress until the exact linux/amd64 and linux/arm64
  candidate images pass cold persistent-volume acceptance; this documentation
  correction does not establish publication or live Coolify deployment.

```
<!-- /evidence-field -->

