---
schema: 1
id: E-HOSTED-SESSION-001
---

# E-HOSTED-SESSION-001

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-SESSION-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M8a.10
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-SEC-002
- JST-SEC-006
- JST-API-012
- JST-UI-011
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

- Cargo.lock
- crates/jj-store-http/src/browser_session.rs
- crates/jj-store-http/src/browser_session/tests.rs
- crates/jj-store-http/src/application_events/websocket.rs
- crates/jj-store-http/src/contract.rs
- crates/jj-store-http/src/contract/tests.rs
- crates/jj-store-http/src/lib.rs
- crates/jj-store-server/Cargo.toml
- crates/jj-store-server/src/browser_sessions.rs
- crates/jj-store-server/src/lib.rs
- crates/jj-store-server/src/process/preparation.rs
- schemas/openapi.json
- docs/site/reference/api/installation.md
- docs/site/reference/api/types.md
- docs/site/reference/configuration.md
- docs/site/reference/environment.md
- docs/site/reference/security.md
- docs/site/technical/lifecycle.md
- docs/site/guides/browsing.md
- docs/site/guides/settings.md
- docs/site/reference/transport.md
- docs/maintenance/coverage.json
- web/src/lib/api/browser-session.ts
- web/src/lib/api/credentials.ts
- web/src/lib/api/application-events-websocket.ts
- web/src/lib/api/application-events.ts
- web/src/lib/api/bootstrap.ts
- web/src/lib/api/client.ts
- web/src/lib/api/directory-client.ts
- web/src/lib/api/generated.ts
- web/src/lib/api/repositories.ts
- web/src/lib/api/server-administration-client.ts
- web/src/lib/connections/agent-transport.ts
- web/src/lib/controller/production-store-actions.ts
- web/src/lib/controller/production-browser-sessions.ts
- web/src/lib/controller/production-store-connect.ts
- web/src/lib/controller/production-store-controller.svelte.ts
- web/src/lib/controller/production-store-lifecycle.svelte.ts
- web/src/lib/controller/production-store-view.ts
- web/src/lib/ui/store-application/StoreConnection.svelte
- web/tests/client.test.ts
- web/tests/vite/production-store-bootstrap.test.ts
- web/tests/vite/application-events-websocket.test.ts
- spec/src/current/contracts/security/02-requirements.md
- spec/src/current/contracts/api/04-requirements.md
- spec/src/current/contracts/api/05-bootstrap-and-browser-admission.md
- spec/src/current/contracts/api/12-collaboration-read-transport.md
- spec/src/current/contracts/ui/03-requirements.md
- spec/src/current/contracts/compatibility/02-requirements.md
- spec/src/current/progress/M8a/index.md
- spec/src/current/verification/api.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-server/src/browser_sessions.rs#encrypted_session_survives_store_reopen_and_revocation
- crates/jj-store-server/src/browser_sessions.rs#expired_and_tampered_session_records_fail_closed
- crates/jj-store-http/src/browser_session/tests.rs#login_cookie_authenticates_reads_conflicts_with_bearer_and_logout_revokes
- crates/jj-store-http/src/browser_session/tests.rs#websocket_accepts_cookie_session_without_bearer_in_hello
- crates/jj-store-http/src/contract/tests.rs#contract_inventory_covers_security_methods_media_and_task_bodies
- web/tests/vite/production-store-bootstrap.test.ts#authenticated bootstrap accepts one token and exposes every authorized repository
- web/tests/vite/production-store-bootstrap.test.ts#authenticated bootstrap restores its secure browser session after a cold refresh
- web/tests/vite/application-events-websocket.test.ts#secure browser sessions authenticate the socket with its cookie, not the hello frame
- web/tests/client.test.ts#bootstrap_and_local_clients_use_protocol_binding_without_credentials
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
CARGO_INCREMENTAL=0 pnpm dev:cargo -- test -p jj-store-server --lib browser_sessions::tests --locked
```

**Notes**

Two encrypted persistence, reopen, expiry, tamper and revocation tests pass. The
macOS linker reports its existing compact-unwind size warning only.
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
CARGO_INCREMENTAL=0 pnpm dev:cargo -- test -p jj-store-http --lib browser_session::tests --locked
```

**Notes**

Two exact HTTP/WebSocket regressions pass, including login rotation, secure
cookie authentication, bearer/cookie ambiguity denial, logout revocation and a
cookie-authenticated WebSocket hello with no bearer token.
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
pnpm exec vitest run --config catalog/vitest.config.ts --project catalog-unit web/tests/vite/production-store-bootstrap.test.ts web/tests/vite/application-events-websocket.test.ts
pnpm exec tsx --test web/tests/client.test.ts
pnpm web:check
```

**Notes**

Focused controller and WebSocket acceptance passes 10 tests; the independent
client suite passes 10 tests; the clean hosted Svelte check reports zero errors
and zero warnings in run `jj-store-validation-ab8ee688-bc30-4442-906c-d5518a23deaf`.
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
pnpm contracts:check
```

**Notes**

Generated OpenAPI and TypeScript match, 300 actual HTTP/SSE responses conform,
and all eight contract-validator tests pass in clean validation run
`jj-store-validation-a0702701-92a4-4380-9205-d4db5c4cc124`. An earlier parallel
attempt did not start because it collided with the owned `web:check` validation
lease; the isolated canonical rerun is the result recorded here.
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
pnpm docs:check
```

**Notes**

The 144-file documentation closure passes with all links and anchors valid in
clean validation run `jj-store-validation-567996bc-d7c5-41d2-a82b-ca93e51e3fce`.
<!-- /run -->

<!-- run -->
### Run 6

```yaml
result: fail
failures: 3
hasNote: true
noteEncoding: markdown
```

```shell
pnpm spec:check
```

**Notes**

Specification validation, documentation and catalog cold-browser preparation
pass before the optional broad Storybook closure reports three failures outside
the hosted-session impact surface: a reaction accessible-name lookup,
`AgentDiscussion` reaction-label axe output and a missing WorkspaceFiles
`Comparison range` lookup. Run
`jj-store-validation-b9b87916-c92f-46a7-864c-1a6eed9d24f7`; no production,
fixture or story files for those surfaces changed in this slice.
<!-- /run -->

<!-- run -->
### Run 7

```yaml
result: fail
failures: 2
hasNote: true
noteEncoding: markdown
```

```shell
pnpm exec vitest run --config catalog/vitest.config.ts --project storybook catalog/components/store-application/AgentChatBody.stories.svelte catalog/components/store-application/AgentDiscussion.stories.svelte catalog/components/store-application/WorkspaceFiles.stories.svelte
```

**Notes**

The exact current-revision rerun passes 31 of 33 tests, including all
`AgentDiscussion` tests, and reproduces only the reaction lookup and
WorkspaceFiles comparison-range failures. An isolated Jujutsu workspace at
unchanged parent `620a247f` reproduces the reaction failure and WorkspaceFiles
failure family too, confirming they predate the hosted-session implementation.
The parent probe also encountered cold optimizer/import noise, so it is evidence
of those two matching symptoms rather than a clean parent Storybook result.
The first current-revision attempt was blocked before test discovery because
the lockfile-matched Playwright shell was absent; installing the repository's
documented Chromium headless shell enabled the reported rerun.
The unrelated Storybook repairs remain a separate follow-up under the targeted
verification policy; no assertions were changed or weakened here.
<!-- /run -->

<!-- run -->
### Run 8

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
pnpm format:check
pnpm exec spec-validator validate --json
pnpm check:progress
```

**Notes**

Rust and Prettier formatting pass in clean validation run
`jj-store-validation-a4a898e9-d385-4fd4-96c9-1983501ad082`; the final
specification/evidence graph and milestone mapping validate after this record's
broad-lane disclosure.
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

jj-store 0.2.0; HTTP protocol 1; browser-session record and response version 1;
Rust 1.99.0; pnpm 10.32.1; OpenAPI 3.1.0.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Adds three OpenAPI operations and one opaque cookie security scheme. Private
session key/record files are owner-only; records use version 1 AES-256-GCM
ciphertext and are neither repository objects nor backup data. Repository,
WAL, receipt, bearer and LocalTrusted formats are unchanged.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Authenticated browsers exchange one manual repository bearer credential for a
seven-day `__Host-jj-store-session` cookie. The web client persists only an
opaque sentinel, restores state through `/v1/session`, authenticates REST and
WebSocket reads through the server-side session, rotates on login and revokes on
sign-out. Server records survive process restart under the private state
directory and fail closed after expiry or tampering. Bearer CLI/HTTP clients and
LocalTrusted behavior remain unchanged.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Implement and qualify the separate trusted-proxy, hosted-storage, backup/restore
and retained-read parity slices without weakening this session boundary.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: Added JST-API-012 and updated the owning security, bootstrap/browser, collaboration-read, UI and compatibility topics plus generated OpenAPI/TypeScript.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: updated
reason: M8a.10 is complete with focused server, HTTP, web and generated-contract acceptance; parent M8a remains deferred on its independent proxy, storage, backup and platform gates.

```
<!-- /evidence-field -->

