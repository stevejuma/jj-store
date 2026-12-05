---
schema: 1
id: E-M12-013
---

# E-M12-013

<!-- evidence-field:id markdown -->
## Id

E-M12-013
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M12
- M12.3
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-GIT-004
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-05
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

native-git-documentation-review-correction
<!-- /evidence-field -->

<!-- evidence-field:revision markdown -->
## Revision

Enclosing Jujutsu change olmvwmll.
<!-- /evidence-field -->

<!-- evidence-field:before markdown -->
## Before

PR 139's protected native Git conversion change passed the specification and
release-policy gate, but its GitHub Pages build stopped at the mapped-source
documentation review. The changed closure bound required fresh `configuration`
and `local` review receipts before the reference site could be rendered.
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- docs/maintenance/coverage.json
- spec/src/current/contracts/documentation/02-requirements.md
- spec/src/current/progress/M12/history/M12/index.md
- spec/src/current/progress/M12/history/M12.3/index.md
- spec/src/history/2026/12/05/E-M12-013/index.md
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
GitHub Actions 47510559048 / Publish specification to GitHub Pages / build
pnpm docs:review configuration "<specific fixed closure-bound review>"
pnpm docs:review
```

**Notes**

The hosted render failed with `Documentation review required: configuration`.
After recording the specific configuration review, the complete local review
correctly identified the independently changed `local` mapped-source fingerprint.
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
pnpm docs:review local "<specific local conversion review>"
pnpm docs:review
```

**Notes**

Specific configuration and local receipts now record the fixed three-GiB
aggregate bound, unchanged per-object, record-count and depth guards, explicit
local conversion, unchanged hosted storage authority and absence of a
repository-controlled setting. The complete mapped-source documentation review
passes.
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

macOS ARM64; Node 24.15.0; pnpm 10.32.1; jj-store 0.4.0 PR 139 source
67cd26cd71a9eebc1a3b547352d17788aff25665.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No native object, WAL, manifest, receipt, Git representation, HTTP or
configuration format change. This correction updates mapped-source review
receipts only.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Record the required documentation review for the already-qualified fixed native
Git aggregate bound without changing that bound or its remaining safety guards.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Pass hosted Pages and Rust checks, release the CLI, retry the hosted repository
fetch and record its durable native operation separately.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: The production conversion contract and qualified limits remain as
  recorded by E-M12-011. This correction records the required configuration and
  local documentation review receipts.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M12 and M12.3 remain Done. Hosted Pages and Rust checks, CLI release and
  live large-repository publication remain explicit gates.
```
<!-- /evidence-field -->
