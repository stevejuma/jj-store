---
schema: 1
id: E-AUTHENTICATED-UI-POLISH-001
---

# E-AUTHENTICATED-UI-POLISH-001

<!-- evidence-field:id markdown -->
## Id

E-AUTHENTICATED-UI-POLISH-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M27
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-API-011
- JST-API-012
- JST-UI-011
- JST-UI-015
- JST-UI-022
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

- web/src/lib/ui/store-settings/StorePasskeySettings.svelte
- catalog/components/store-application/StorePasskeySettings.stories.svelte
- web/src/lib/ui/store-agent-execution/StoreAgentRequestRecovery.svelte
- catalog/components/store-application/AgentExecution.stories.svelte
- spec/src/current/contracts/ui/03-requirements.md
- spec/src/current/verification/ui-02.md
- spec/src/current/verification/ui-04.md
- spec/src/current/progress/M27/index.md
- spec/src/history/2026/12/02/E-AUTHENTICATED-UI-POLISH-001/index.md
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
```

```shell
pnpm exec vitest run --config catalog/vitest.config.ts --project storybook catalog/components/store-application/StorePasskeySettings.stories.svelte
```

**Notes**

Before the production correction, 4 of 5 stories passed. The registered
passkey lifecycle regression failed because the form fields had no padded
wrapper; the screenshot also showed the registered row flush to the card edge,
without its settings icon and with adjoining borders.
<!-- /run -->

<!-- run -->
### Run 2

```yaml
result: pass
failures: 0
```

```shell
pnpm exec vitest run --config catalog/vitest.config.ts --project storybook catalog/components/store-application/StorePasskeySettings.stories.svelte
```

**Notes**

All 5 stories passed. The lifecycle story verifies at least 12 px horizontal
row/form padding, the shared settings icon, and no outer or first-row top border.
<!-- /run -->

<!-- run -->
### Run 3

```yaml
result: fail
failures: 1
```

```shell
pnpm exec vitest run --config catalog/vitest.config.ts --project storybook catalog/components/store-application/AgentExecution.stories.svelte
```

**Notes**

The new reconnect assertion reproduced the screenshot: 13 of 14 stories
passed, while UnknownRetainsGallery found an orphaned `span[role=status]` whose
only text was `Unknown` beneath the gallery.
<!-- /run -->

<!-- run -->
### Run 4

```yaml
result: pass
failures: 0
```

```shell
pnpm exec vitest run --config catalog/vitest.config.ts --project storybook catalog/components/store-application/AgentExecution.stories.svelte
```

**Notes**

All 14 stories passed. A connection failure now renders Unknown activity only
for an actual session or retained request; the directory keeps its explanatory
availability notice, gallery, disabled unsafe actions and recovery toast.
<!-- /run -->

<!-- run -->
### Run 5

```yaml
result: fail
failures: 1
```

```shell
pnpm web:check
```

**Notes**

The Docker validation wrapper stopped before the lane because its default
8-CPU allocation exceeds the 5 CPUs exposed by the local Docker Desktop VM.
No web diagnostic ran in this attempt.
<!-- /run -->

<!-- run -->
### Run 6

```yaml
result: pass
failures: 0
```

```shell
JJ_STORE_VALIDATION_RUNTIME=native pnpm web:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm catalog:check
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:ui-ownership
```

**Notes**

The supported native runtime reported zero Svelte errors or warnings, accepted
all 492 catalog modules, passed Storybook parity and retained repository-owned
UI boundaries. Specification validation covered 4,818 chapters and 213
requirements.
<!-- /run -->

<!-- run -->
### Run 7

```yaml
result: pass
failures: 0
```

```shell
pnpm exec prettier --check web/src/lib/ui/store-settings/StorePasskeySettings.svelte catalog/components/store-application/StorePasskeySettings.stories.svelte web/src/lib/ui/store-agent-execution/StoreAgentRequestRecovery.svelte catalog/components/store-application/AgentExecution.stories.svelte spec/src/current/contracts/ui/03-requirements.md spec/src/current/verification/ui-02.md spec/src/current/verification/ui-04.md spec/src/current/progress/M27/index.md spec/src/history/2026/12/02/index.md spec/src/history/2026/12/02/E-AUTHENTICATED-UI-POLISH-001/index.md
pnpm exec spec-validator validate --json
JJ_STORE_VALIDATION_RUNTIME=native pnpm history:check
```

**Notes**

Changed source and specification files use repository formatting. All eight
canonical validators passed with no findings, and the History client contracts
and TypeScript check passed.
<!-- /run -->

<!-- run -->
### Run 8

```yaml
result: fail
failures: 1
```

```shell
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:check
```

**Notes**

Dependency intake and the validator passed before documentation reference
generation reached the managed-Cargo disk guard. The host had 22.2 GiB free
against its 30 GiB minimum, and another live jj-store target was explicitly
skipped. This was a local infrastructure stop, not a specification finding;
hosted CI remains the aggregate gate.
<!-- /run -->

<!-- run -->
### Run 9

```yaml
result: pass
failures: 0
```

```shell
JJ_STORE_VALIDATION_RUNTIME=native pnpm check:progress
JJ_STORE_VALIDATION_RUNTIME=native pnpm spec:first -- --head @- --base @--
```

**Notes**

Progress accepted 190 tasks and 1,114 evidence records. Spec-first mapped all
four protected UI/catalog files through the qualified confirmation and the
updated canonical UI chapter.
<!-- /run -->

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

jj-store 0.2.0 at main `f30512d43902`; @lapismd/spec-validator 0.2.1;
Vitest 5.1.2; repository-pinned Playwright Chromium.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Svelte 5 components, Svelte CSF Storybook interactions and Markdown
specification/evidence.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

This UI-only slice aligns authenticated passkey management with existing
Community and Design Core settings composition: padded icon-led rows, padded
form/empty states and one separator between surfaces. It also removes an
unscoped reconnect activity label from the Agents directory without changing
session activity, retained requests, authentication or authorization.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Run focused checks, land the exact head, then restart the separately governed
v0.2.0 release publication.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: unchanged
reason: This is presentation-only; JST-UI-011 now makes the existing settings composition explicit, while public API, authentication, authorization, session and agent execution contracts are unchanged.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M27 remains In progress; this presentation repair does not qualify remaining Linux, real-storage, desktop-delivery, provider or visual gates.
```
<!-- /evidence-field -->
