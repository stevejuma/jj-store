---
schema: 1
id: E-HOSTED-HISTORY-IMPORT-CI-006
---

# E-HOSTED-HISTORY-IMPORT-CI-006

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-HISTORY-IMPORT-CI-006
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M18.10
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-DOC-002
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-04
<!-- /evidence-field -->

<!-- evidence-field:revision markdown -->
## Revision

Enclosing Jujutsu change spvmnunq
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- docs/site/cli/jj-agent.md
- spec/src/current/progress/M18/history/M18.10/index.md
- spec/src/history/2026/12/04/SUMMARY.nav.md
- spec/src/history/2026/12/04/index.md
- spec/src/history/2026/12/04/E-HOSTED-HISTORY-IMPORT-CI-006/SUMMARY.nav.md
- spec/src/history/2026/12/04/E-HOSTED-HISTORY-IMPORT-CI-006/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

[]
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
gh api --allow-escape-sequences repos/stevejuma/jj-store/actions/jobs/144706607641/logs
```

**Notes**

The application and Help inputs job for 4f98f053 reported an exact CLI reference mismatch after building the application assets.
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
gh run download -R stevejuma/jj-store 47235564297 --name generated-reference --dir .local/validation/generated-reference
JJ_STORE_DOC_REFERENCE=.local/validation/generated-reference/reference-fixture pnpm docs:generate
cmp docs/site/cli/jj-agent.md .local/validation/generated-reference/docs__site__cli__jj-agent.md
JJ_STORE_DOC_REFERENCE=.local/validation/generated-reference/reference-fixture pnpm docs:build
```

**Notes**

The focused hosted run built and executed the production Rust reference generator at 3ceee8d2. The local adapter replayed its exact JSON inventory. Clap removed terminal periods from the new one-line help descriptions. Generated Markdown matched the hosted artifact byte for byte, and the strict 146-file Help build passed with valid links and anchors.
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

Rust 1.99.0, Clap 4.6 and Node 24.15.0.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Production CLI parser JSON inventory and generated Markdown Help.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Generated hosted-history CLI reference and strict Help render. Native and browser acceptance are separate runs.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Verify the updated Help input job on the pushed branch.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: JST-DOC-002 is unchanged. The checked-in reference now uses the exact registered CLI parser output.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M18.10 remains In progress pending native and real RustFS qualification.

```
<!-- /evidence-field -->

