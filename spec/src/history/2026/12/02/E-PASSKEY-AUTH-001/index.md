---
schema: 1
id: E-PASSKEY-AUTH-001
---

# E-PASSKEY-AUTH-001

<!-- evidence-field:id markdown -->
## Id

E-PASSKEY-AUTH-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M27
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-API-012
- JST-SEC-002
- JST-SEC-006
- JST-UI-011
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

- Cargo.lock
- crates/jj-store-server/Cargo.toml
- crates/jj-store-http/src/browser_session.rs
- crates/jj-store-http/src/browser_session/tests.rs
- crates/jj-store-http/src/contract.rs
- crates/jj-store-http/src/lib.rs
- crates/jj-store-server/src/browser_sessions.rs
- crates/jj-store-server/src/config.rs
- crates/jj-store-server/src/process/preparation.rs
- crates/jj-store-server/tests/configuration.rs
- web/src/lib/controller/contracts.ts
- web/src/lib/controller/controller-actions.ts
- web/src/lib/controller/global-settings-navigation.ts
- web/src/lib/api/passkeys.ts
- web/src/lib/controller/passkey-management.ts
- web/src/lib/controller/production-browser-sessions.ts
- web/src/lib/controller/production-store-controller.svelte.ts
- web/src/lib/controller/production-store-view.ts
- web/src/lib/controller/store-error.ts
- web/src/lib/ui/store-application/StoreApplicationRoot.svelte
- web/src/lib/ui/store-application/StoreConnection.svelte
- web/src/lib/ui/store-settings/StorePasskeySettings.svelte
- web/src/lib/ui/store-settings/StoreSettings.svelte
- web/src/lib/ui/store-settings/StoreSettingsNavigation.svelte
- web/src/lib/ui/store-settings/StoreSettingsPage.svelte
- web/src/lib/ui/store-settings/global-settings-skeleton.ts
- web/tests/passkeys.test.ts
- catalog/components/store-application/SettingsNavigation.stories.svelte
- catalog/components/store-application/StoreConnection.stories.svelte
- catalog/components/store-application/StorePasskeySettings.stories.svelte
- schemas/openapi.json
- scripts/contracts.test.mjs
- web/src/lib/api/generated.ts
- docs/maintenance/coverage.json
- docs/site/guides/browsing.md
- docs/site/guides/settings.md
- docs/site/reference/api/installation.md
- docs/site/reference/api/types.md
- docs/site/reference/configuration.md
- docs/site/reference/security.md
- spec/src/current/contracts/api/04-requirements.md
- spec/src/current/contracts/api/05-bootstrap-and-browser-admission.md
- spec/src/current/contracts/architecture/33-hosted-rustfs-image.md
- spec/src/current/contracts/cli/23-app-managed-operational-configuration.md
- spec/src/current/contracts/compatibility/01-compatibility-and-release.md
- spec/src/current/contracts/documentation/14-hosted-deployment.md
- spec/src/current/contracts/security/02-requirements.md
- spec/src/current/contracts/ui/03-requirements.md
- spec/src/current/governance/01-specification-governance.md
- spec/src/current/progress/M27/index.md
- spec/src/current/verification/api.md
- spec/src/current/verification/doc.md
- spec/src/current/verification/sec.md
- spec/src/current/verification/ui-02.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-http/src/browser_session/tests.rs#passkey_login_is_public_reauthorizes_and_issues_the_normal_session_cookie
- crates/jj-store-server/src/browser_sessions.rs#passkey_registration_authentication_reopen_and_revocation
- crates/jj-store-server/src/browser_sessions.rs#passkeys_require_https_or_localhost_without_blocking_token_sessions
- crates/jj-store-server/tests/configuration.rs#reverse_proxy_http_requires_https_authenticated_public_origin
- web/tests/passkeys.test.ts#passkey authentication decodes options and encodes the assertion
- web/tests/passkeys.test.ts#passkey registration decodes the user and returns the server record
- web/tests/global-settings-navigation.test.ts#global loading geometry follows every selected subtab
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: pass
failures: 0
```

```shell
pnpm validate:docker validation:rust check -p jj-store-http -p jj-store-server --tests --locked
```

**Notes**

The current source passed affected HTTP/server test compilation in isolated run
`jj-store-validation-16779124-d052-4081-9b2b-0b05108cc9ce`.
<!-- /run -->

<!-- run -->
### Run 2

```yaml
result: pass
failures: 0
```

```shell
pnpm validate:docker validation:rust test -p jj-store-http -p jj-store-server passkey -- --nocapture
```

**Notes**

Three passkey tests passed in isolated run
`jj-store-validation-ad85d94a-f163-4cc7-bded-74af96be48d8`: HTTP login issued
the normal session after discovery; the WebAuthn SoftPasskey flow registered,
persisted/reopened, authenticated once and revoked; insecure non-localhost
origins retained token sessions without passkeys. Persisted records were also
checked not to contain the plaintext bearer value.
<!-- /run -->

<!-- run -->
### Run 3

```yaml
result: pass
failures: 0
```

```shell
pnpm validate:docker validation:rust test -p jj-store-server --test configuration reverse_proxy_http_requires_https_authenticated_public_origin -- --exact --nocapture
```

**Notes**

One test passed with 18 filtered out in run
`jj-store-validation-b880b6f0-0870-43f0-85b5-f5bb52e500f2`. Authenticated
`http://localhost` development remains loopback-only; shared HTTP and invalid
reverse-proxy combinations remain rejected.
<!-- /run -->

<!-- run -->
### Run 4

```yaml
result: pass
failures: 0
```

```shell
pnpm exec tsx --test web/tests/passkeys.test.ts web/tests/global-settings-navigation.test.ts
```

**Notes**

Passed 7 tests: WebAuthn option/credential binary conversion plus all retained
global Settings route and loading-skeleton cases.
<!-- /run -->

<!-- run -->
### Run 5

```yaml
result: pass
failures: 0
```

```shell
pnpm web:check
```

**Notes**

The governed remote lane reported 0 errors and 0 warnings in run
`jj-store-validation-405d24d6-895c-4920-b112-e020c1bdf7b1`.
<!-- /run -->

<!-- run -->
### Run 6

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:storybook -- catalog/components/store-application/StoreConnection.stories.svelte catalog/components/store-application/StorePasskeySettings.stories.svelte
```

**Notes**

The native lane stopped before running tests because Playwright 1.65.1's local
Chromium executable was not installed. No host browser cache was mutated; Run 7
used the governed browser image.
<!-- /run -->

<!-- run -->
### Run 7

```yaml
result: pass
failures: 0
```

```shell
pnpm test:storybook -- catalog/components/store-application/StoreConnection.stories.svelte catalog/components/store-application/StorePasskeySettings.stories.svelte
```

**Notes**

Passed 12 Chromium interaction/accessibility stories across two files in run
`jj-store-validation-668cc6c1-a632-4ac7-8f02-bad8838988da`, including passkey
login, add/remove and all three operational failure-to-toast paths.
<!-- /run -->

<!-- run -->
### Run 8

```yaml
result: pass
failures: 0
```

```shell
JJ_STORE_VALIDATION_RUNTIME=native pnpm test:contracts
```

**Notes**

Passed 9 OpenAPI contract tests, including explicit discovery of the two public
authentication and four browser-session passkey management routes with strict
request bodies and expected security declarations.
<!-- /run -->

<!-- run -->
### Run 9

```yaml
result: pass
failures: 0
```

```shell
pnpm validate:docker validation:rust run --quiet --locked -p jj-store-http --example openapi
```

**Notes**

Run `jj-store-validation-3e5ffac4-2170-4050-adfd-36f70613ed9f` emitted the
complete OpenAPI 3.1 document. The repository generator's same Prettier and
openapi-typescript transformations updated `schemas/openapi.json` and
`web/src/lib/api/generated.ts`; the final contract check remains the drift gate.
<!-- /run -->

<!-- run -->
### Run 10

```yaml
result: pass
failures: 0
```

```shell
pnpm docs:check
pnpm format:check && pnpm catalog:check && pnpm check:ui-ownership
pnpm contracts:check && pnpm spec:validate && pnpm spec:first
pnpm check:progress && pnpm history:check
```

**Notes**

Final governed gates passed in isolated runs: documentation
`jj-store-validation-71d6d281-db6e-49dc-bb01-d2aef8dea9ea`; formatting
`jj-store-validation-11722b16-5c52-49a5-b50e-0a7f3d4c9989`; catalog diagnostics
and parity `jj-store-validation-a882fa6f-0350-40f3-8a51-02854b547ce8`; UI
ownership `jj-store-validation-cd50a653-1c8d-4773-a2ec-fb688ebacfb0`;
generated-contract drift plus 300 actual HTTP/SSE response captures and nine
contract tests `jj-store-validation-b2b7fa5c-93ec-460c-b097-69922e9caca6`;
eight specification validators
`jj-store-validation-fd520b41-5c44-41cd-bd34-9e4a66e02bb4`; spec-first mapping
of 40 protected files to nine canonical chapters
`jj-store-validation-bdda7622-56fd-4cee-a4ed-d490c45e0b22`; progress
`jj-store-validation-fcbb9d7b-b9cc-48c5-b08f-4a4a6b34f7d8`; and history
contracts `jj-store-validation-87ed652b-8b58-4929-9ddb-4c6f287b3b74`.
<!-- /run -->

<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Complete final specification, documentation, formatting and generated-contract drift gates on the committed head.
- Merge and publish the image, deploy it to jj.ju.ma and complete one hardware passkey registration/login/reload/revocation acceptance flow.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

jj-store 0.2.0 source; `webauthn-rs` 0.6.2; OpenAPI 3.1; Playwright 1.65.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Browser session record version 1 is retained. Passkey records use private
version 1 JSON containing WebAuthn public credential state, a bounded label,
token ID and AES-256-GCM encrypted bearer binding. No repository, object, WAL,
manifest, RustFS or verified-backup format changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Add first-party WebAuthn passkey registration, listing, revocation and login for
authenticated secure origins and authenticated `http://localhost` development.
Token login remains bootstrap/recovery. Passkey proof resolves the original
encrypted token binding, re-runs current repository discovery and issues the
existing Secure/HttpOnly/SameSite session cookie. Challenges are memory-only,
bounded, single-use and five-minute expiring. The UI adds login and Personal →
Security management with controller-owned fetchers and Design Core toasts.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Land the green pull request, publish and redeploy the image, then register the
first passkey at `https://jj.ju.ma` and verify login, reload, live permission
changes and revocation while retaining the recovery token.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-API-012, JST-SEC-002/006 and JST-UI-011 now govern passkeys as an
  additive browser proof bound to existing bearer authority. The API, security,
  UI and hosted-deployment chapters define routes, custody, ceremony limits,
  reauthorization, secure origins, recovery and R2 exclusion.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M27 remains In progress. Passkey authentication does not qualify its
  outstanding Linux real-storage, desktop delivery, provider, hostile-user or
  visual gates.

```
<!-- /evidence-field -->

