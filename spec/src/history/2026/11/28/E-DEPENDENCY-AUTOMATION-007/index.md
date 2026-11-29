---
schema: 1
id: E-DEPENDENCY-AUTOMATION-007
---

# E-DEPENDENCY-AUTOMATION-007

<!-- evidence-field:id markdown -->
## Id

E-DEPENDENCY-AUTOMATION-007
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M30
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-ARCH-005
- JST-ARCH-002
- JST-ADAPT-008
- JST-COMPAT-003
- JST-DOC-002
- JST-JJ-005
- JST-UI-001
- JST-GOV-002
- JST-GOV-003
- JST-GOV-007
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-11-28
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:revision markdown -->
## Revision

Jujutsu change `ryzomwoy` based on canonical main `f2e26d27`.
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- .github/dependabot.yml
- .github/workflows/release.yml
- Cargo.lock
- package.json
- pnpm-lock.yaml
- packages/jj-history/package.json
- scripts/history-client.test.mjs
- catalog/fixtures/AppearanceOverlayFixture.svelte
- catalog/fixtures/SyncSettingsFixture.svelte
- catalog/vitest.config.ts
- crates/jj-store-jj/Cargo.toml
- crates/jj-store-jj/src/query/prepared/disk.rs
- crates/jj-store-jj/src/query/prepared/filters.rs
- crates/jj-store-read-index/Cargo.toml
- crates/jj-store-read-index/src/storage.rs
- crates/jj-store-server/Cargo.toml
- crates/tauri-plugin-jj-store/Cargo.toml
- runtime/embedded-rustfs/Cargo.lock
- docs/maintenance/coverage.json
- spec/src/current/contracts/adapters/12-custom-data-read-indexes.md
- spec/src/current/contracts/architecture/14-bounded-application-read-ownership.md
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/contracts/compatibility/11-installation-operational-settings-contracts.md
- spec/src/current/contracts/documentation/03-delivery-and-validation.md
- spec/src/current/contracts/jj-integration/25-query-membership-capabilities-continued-2.md
- spec/src/current/contracts/ui/01-storybook-presentation-catalog.md
- spec/src/current/governance/06-verification-scope.md
- spec/src/current/progress/M30/index.md
- spec/src/history/2026/11/28/E-DEPENDENCY-AUTOMATION-007/index.md
- spec/src/history/2026/11/28/index.md
- spec/src/history/2026/11/28/SUMMARY.nav.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/automation-governance.test.mjs#Dependabot keeps the contracted
  Changesets action pin and version-independent index sources
- scripts/history-client.test.mjs#history package exports built independent
  entries and matches its native schema
- crates/jj-store-jj/src/query/prepared/disk.rs#scratch_tables_survive_batch_boundaries_and_refuse_quota_overflow
- crates/jj-store-read-index/tests/persistence.rs#reopen_uses_exact_admitted_facts_and_changed_facts_rebuild
- crates/jj-store-server/src/local_repositories/watcher.rs#heads_and_atomic_packed_refs_replacement_send_hints_without_history_reads
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: fail
failures: 150
hasNote: true
noteEncoding: markdown
```

```shell
Dependabot PR #101; Vitest 5 before project configuration migration
```

**Notes**

The grouped npm proposal initially failed formatting in 443 files when it also
selected prettier-plugin-svelte 4. The focused tooling sample passed 13 and
failed 5, while Vitest 5 passed 43 files and failed 150 because inherited
projects and browser-only `fileParallelism` placement no longer matched the
supported configuration. The formatter major, TypeScript 7, Node types 26,
Bits UI 2.22 and Changesets v3 were removed and added to Dependabot's hold
policy.
Prettier 3.10 is also held because it reflows 177 governed/generated files;
the lock retains main's qualified 3.9.9 resolution without source churn.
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
pnpm web:check
pnpm catalog:check
pnpm catalog:test
pnpm client:build
node --test scripts/automation-governance.test.mjs
```

**Notes**

Web and catalog type checks report zero errors and warnings. Catalog units pass
193/193 files with 1,221 assertions and one intentional skip. The client build
passes and all seven dependency-automation governance assertions pass. The
focused tooling sample improves to 16 passing with two local-only failures from
the deliberately pruned pnpm metadata cache; the remote clean-install and hosted
tooling lanes own registry metadata resolution.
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
pnpm validation:rust -- check --locked -p jj-store-jj -p jj-store-read-index
pnpm validation:rust -- test --locked -p jj-store-jj -p jj-store-read-index
```

**Notes**

Remote Rust 1.99 validation compiles both redb consumers. All default unit,
integration, persistence, query and doc-test targets pass; only the existing
explicit environment-gated JJ and RustFS probes remain ignored. The original
quota regression, prepared substring-filter regression and read-index
persistence/query suites all pass against redb 5.0.0.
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
pnpm validation:rust -- test --locked -p jj-store-server
pnpm validation:rust -- check --locked -p tauri-plugin-jj-store
```

**Notes**

The complete default server suite passes against notify 9.0.0: the 223-test
library target reports 218 passing and five intentional environment-gated
ignores, and every default integration/doc-test target passes. The optional
Tauri plugin package compiles against Tauri 2.12.7. An additional Linux
`--all-features` probe reached the expected GTK/GLib system-library prerequisite
absent from the generic Rust image; the hosted native setup remains the deciding
gate for the optional feature.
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
pnpm docs:review custom-data-indexes "Confirmed the redb 5 API adaptation preserves documented rebuildable index behavior, quotas, and formats; no guide change is required."
node -e 'import("./scripts/spec/navigation-update.mjs").then(({updateNavigation}) => updateNavigation())'
```

**Notes**

The custom-data-index documentation fingerprint now covers the redb 5 source,
and M30 plus generated navigation stays at the enforced 400-line limit. The
current adapter and distribution chapters record the unchanged authority and
format boundaries.
<!-- /run -->

<!-- run -->
### Run 6

```yaml
result: fail
failures: 229
hasNote: true
noteEncoding: markdown
```

```shell
pnpm format:check
pnpm check:progress
pnpm spec:validate
pnpm spec:first
```

**Notes**

Forcing Prettier 3.6.2 below main's resolved 3.9.9 flagged 229 existing files,
so the hold retains main's formatter instead. The first progress run rejected
prose test references and nonempty gaps; the first spec validation found one
405-line chapter, and spec-first identified four indirect contract families plus
governance. The evidence schema, chapter bounds and unchanged-contract coverage
were corrected without weakening any gate.
<!-- /run -->

<!-- run -->
### Run 7

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
pnpm format:check
pnpm test:governance
pnpm test:spec
pnpm release:check
pnpm check:progress
pnpm spec:validate
pnpm spec:first
```

**Notes**

Clean remote validation passes formatting on Prettier 3.9.9, 34 dependency
intake plus 122 governance tests, 31 specification tests and 97 release tests
with all 28 Cargo packages admitted. Progress validates 187 tasks and 1,072
evidence records; specification validation covers eight validators, 4,722
chapters and 212 requirements. Spec-first covers 19 protected files through
eight owning chapters.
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

Rust 1.99.0; redb 5.0.0; notify 9.0.0; Tauri 2.12.7; Node 22+; pnpm 10.32.1;
Vitest 5.1.1; Svelte 5.59.1; Playwright 1.65.1; Storybook 10.6.8;
Prettier 3.9.9; prettier-plugin-svelte 3.5.2; TypeScript 5.9.3; Node types
24.19.0; Bits UI 2.19.5.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No authoritative, portable or persisted product format changes. redb databases
remain private rebuildable derived data with version-1 rows and postings. npm,
Cargo and workflow lock identities change only to the accepted dependency set.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Consolidate the compatible npm, Cargo and GitHub Actions dependency proposals;
repair the exact compilation, type, unit, tooling and configuration regressions;
and hold incompatible or separately governed major migrations.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Open the consolidated pull request, require its complete hosted gate, merge it,
close the superseded Dependabot pull requests, and verify the exact-source main
container image before deployment.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: The accepted updates preserve JST-ARCH-005 publication authority and
  JST-ADAPT-008's private rebuildable-index formats, quotas and fallbacks. The
  separately governed formatter, compiler, component and Changesets majors stay
  held instead of weakening those contracts.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M30 remains In progress. This slice repairs and qualifies dependency
  intake but does not close the existing release, platform or provider gaps;
  hosted CI and the exact-source main image remain explicit operational gates.
```
<!-- /evidence-field -->
