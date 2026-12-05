---
schema: 1
id: E-M12-012
---

# E-M12-012

<!-- evidence-field:id markdown -->
## Id

E-M12-012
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

native-git-test-inventory-correction
<!-- /evidence-field -->

<!-- evidence-field:revision markdown -->
## Revision

Enclosing Jujutsu change vuwqlovy.
<!-- /evidence-field -->

<!-- evidence-field:before markdown -->
## Before

PR 139 introduced the isolated `git_bridge_limits` integration test without a
matching explicit Cargo test entry. Hosted Tooling regression tests failed in
Governance fixtures. The complete local fixture equivalent reproduced 122
passes and one failure: the native test inventory expected `[native]` for this
binary but observed an ungated integration test.
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- crates/jj-store-jj/Cargo.toml
- spec/src/current/progress/M12/history/M12/index.md
- spec/src/current/progress/M12/history/M12.3/index.md
- spec/src/history/2026/12/05/E-M12-012/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/local-history-features.test.mjs#default native retains every integration binary and headless gates native-only tests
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
GitHub Actions PR checks 47509877609 / Tooling regression tests / Governance fixtures
node --test <test:governance fixture files>
```

**Notes**

The hosted governance step failed, and its complete local fixture equivalent
reproduced 122 passing tests and one failure. `git_bridge_limits` had no
`required-features` declaration, so the governance inventory rejected it before
the hosted Rust build could qualify the new regression.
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
node --test --test-name-pattern='default native retains every integration binary and headless gates native-only tests' scripts/local-history-features.test.mjs
node --test scripts/dependency-automation/*.test.mjs
node --test <test:governance fixture files>
```

**Notes**

After declaring `git_bridge_limits` with `required-features = ["native"]`, the
exact failing assertion passed 1/1. Dependency-intake fixtures passed 34/34 and
the complete remaining governance fixture set passed 123/123.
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
a9a1d7ecafa7e8d0c815d232da81390f9bc61f56.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No native object, WAL, manifest, receipt, Git representation, HTTP or Cargo
feature format change. The existing native test feature is applied to one new
integration-test binary.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Restore the repository's fail-closed integration-test feature inventory for the
new aggregate-limit regression. The qualified Git conversion bounds remain
unchanged.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Pass hosted Tooling regression tests and continue the original PR's Rust gates.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: The production conversion contract and all qualified limits remain as
  recorded by E-M12-011; this correction only gates its test binary with the
  existing native feature.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M12 and M12.3 remain Done. Hosted tooling and Rust checks on the amended
  PR head remain the explicit verification gates.
```
<!-- /evidence-field -->
