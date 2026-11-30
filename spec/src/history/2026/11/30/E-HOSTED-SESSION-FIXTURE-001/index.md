---
schema: 1
id: E-HOSTED-SESSION-FIXTURE-001
---

# E-HOSTED-SESSION-FIXTURE-001

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-SESSION-FIXTURE-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M8a.10
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-API-012
- JST-UI-011
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-11-30
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- web/tests/browser/native-browser-fixture.ts
- web/tests/browser/navigation.spec.ts
- web/tests/browser/search.spec.ts
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- web/tests/browser/mutations.spec.ts#repository action menu unlocks the page
- web/tests/browser/navigation.spec.ts#hash route restores snapshot and file through controls reload and browser history
- web/tests/browser/search.spec.ts#command search opens native results and routes through stable identities
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: fail
failures: 20
hasNote: true
noteEncoding: markdown
```

```shell
CI=true JJ_STORE_CI_PREBUILT=1 JJ_STORE_BROWSER_SHARD=2/2 node scripts/ci-browser.mjs browser
```

**Notes**

Hosted run `46351853708` showed that the shared browser fixture returned 404
for the new `/v1/session` exchange. Twenty authenticated scenarios therefore
fell back to sign-in; the first exact failure waited for the application menu.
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
pnpm exec prettier --check web/tests/browser/native-browser-fixture.ts
pnpm exec playwright test --config web/playwright.config.ts web/tests/browser/mutations.spec.ts --grep "repository action menu unlocks the page" --list
```

**Notes**

The repaired fixture parses and formats. It now models session create,
restore and logout and rejects bearer headers after exchange. Hosted execution
remains pending because the live local Rust target cannot be replaced safely.
<!-- /run -->

<!-- run -->
### Run 3

```yaml
result: fail
failures: 2
hasNote: true
noteEncoding: markdown
```

```shell
CI=true JJ_STORE_CI_PREBUILT=1 JJ_STORE_BROWSER_SHARD=2/2 node scripts/ci-browser.mjs browser
```

**Notes**

Hosted run `46357891508` proved session creation and restoration for 52 of 54
shard scenarios. The navigation scenario still expected reload to discard
authentication, and the search scenario still expected the exchanged bearer
token on repository requests. Both assertions contradicted JST-UI-011's durable
opaque session and JST-API-012's post-exchange credential boundary.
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
pnpm exec prettier --check web/tests/browser/native-browser-fixture.ts web/tests/browser/navigation.spec.ts web/tests/browser/search.spec.ts spec/src/history/2026/11/30/E-HOSTED-SESSION-FIXTURE-001/index.md
pnpm exec playwright test --config web/playwright.config.ts web/tests/browser/navigation.spec.ts web/tests/browser/search.spec.ts --list
pnpm web:check
pnpm check:progress
pnpm spec:validate
```

**Notes**

The corrected fixture and assertions format, all three focused browser
scenarios are discovered, and the isolated web check reported zero Svelte
errors or warnings. Progress accepted 190 tasks and 1,102 evidence records;
all eight specification validators accepted 4,788 chapters and 213 requirements.
Local execution remains unavailable because the repository's 30 GiB
build-safety floor correctly rejects the 23.6 GiB free workspace while the
unrelated owned native server remains active.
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
CI=true JJ_STORE_CI_PREBUILT=1 JJ_STORE_BROWSER_SHARD=1/2 node scripts/ci-browser.mjs browser
CI=true JJ_STORE_CI_PREBUILT=1 JJ_STORE_BROWSER_SHARD=2/2 node scripts/ci-browser.mjs browser
```

**Notes**

Hosted run `46359596418` executed the complete application-browser lane on
head `6924760456d568b38758443f43a76231da6533dc`. Shard 1 passed all 60
scenarios and shard 2 passed all 54 scenarios, including the persistent reload
and post-exchange search assertions. No application-browser failures remain.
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

jj-store 0.2.0; HTTP protocol 1; Playwright 1.65.1; pnpm 10.32.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Production HTTP, cookie, repository and storage formats are unchanged.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

The authenticated browser fixture now simulates the opaque same-origin session
lifecycle. Navigation asserts that reload restores the selected file without a
new token prompt, and repository search asserts that the exchanged bearer token
is absent. Production session and LocalTrusted behavior are unchanged.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

None for this correction; both hosted application-browser shards pass.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: The correction changes the shared browser fixture and its stale assertions only; JST-API-012 and JST-UI-011 already govern the production session lifecycle.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M8a.10 remains implemented and both hosted application-browser shards now pass on the corrected fixture.

```
<!-- /evidence-field -->
