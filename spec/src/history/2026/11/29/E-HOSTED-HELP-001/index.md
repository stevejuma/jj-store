---
schema: 1
id: E-HOSTED-HELP-001
---

# E-HOSTED-HELP-001

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-HELP-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M8a.12
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-DOC-003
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

- web/tests/browser/help.spec.ts
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- web/tests/browser/help.spec.ts#failed Help shows the response error in an app toast and recovers through Retry
- web/tests/browser/help.spec.ts#Help page loads keep chrome available and report failed navigation through Retry
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: fail
failures: 4
hasNote: true
noteEncoding: markdown
```

```shell
pnpm exec playwright test --config web/playwright.docs.config.ts
```

**Notes**

Hosted run 46348882883 passed 18 of 22 Help browser checks and failed the two
Help error/retry scenarios in both Chromium and WebKit. Each strict
`role="alert"` selector matched both the expected Help toast and the independent
connection-error toast. The application preserved both scoped notifications;
the regression was the browser assertion assuming that only one alert could
exist.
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
pnpm exec playwright test --config web/playwright.docs.config.ts web/tests/browser/help.spec.ts --grep 'failed Help|Help page loads keep chrome' --reporter=line
```

**Notes**

The exact local rerun was attempted before editing but the managed browser
preview correctly refused to compile because 25.1 GiB was free against the
repository's 30.0 GiB safety floor. No cleanup, build bypass or weakened floor
was used. The assertions now select the Help-owned notification by its stable
message and invoke Retry through that same toast.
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
pnpm exec prettier --check web/tests/browser/help.spec.ts
```

**Notes**

The focused browser regression file matches the repository Prettier policy.
The cold hosted Help lane remains the functional verification authority while
the local build floor is unavailable.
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
GitHub Actions run 46350246613, job 141624457872: Help (Chromium and WebKit)
```

**Notes**

The cold hosted Help job completed successfully on source
`6b4fc51daee1ed28726a1414a4c6cdaa19dc223d`. All 22 browser checks pass across
Chromium and WebKit, including both repaired error/retry scenarios. The job
preserved its results and timing evidence before completion.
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

jj-store 0.2.0; Playwright 1.65.1; Chromium and WebKit from the hosted runner.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No persistent, wire, configuration or browser-session format changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Help error and retry assertions now select the Help-owned application toast by
its stable message while permitting an independent connection-error toast to
coexist. Product behavior is unchanged.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Validate the evidence ledger and push the single source-bound repair.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: The application already satisfies JST-DOC-003 by publishing Help failures through scoped app toasts; this repair removes a test-only single-alert assumption.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M8a.12 remains In progress until native arm64 publication acceptance; this test-only repair does not change its image gate.

```
<!-- /evidence-field -->

