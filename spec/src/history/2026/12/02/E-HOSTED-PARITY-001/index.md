---
schema: 1
id: E-HOSTED-PARITY-001
---

# E-HOSTED-PARITY-001

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-PARITY-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M27
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-SEC-009
- JST-API-001
- JST-API-011
- JST-CLI-005
- JST-UI-022
- JST-ARCH-005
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

- crates/jj-store-service/src/server_settings.rs
- crates/jj-store-service/src/agent_administration.rs
- crates/jj-store-server/src/server_settings.rs
- crates/jj-store-server/src/server_settings/authority.rs
- crates/jj-store-server/src/process/preparation.rs
- crates/jj-store-server/src/installation.rs
- crates/jj-store-server/src/remote_agents/config.rs
- crates/jj-store-http/src/operator_settings.rs
- crates/jj-store-http/src/agent_administration.rs
- crates/jj-store-http/src/contract/tests.rs
- crates/jj-store-http/src/contract.rs
- crates/jj-store-http/src/lib.rs
- crates/jj-store-http/src/server_settings.rs
- crates/jj-store-server/src/connections/transport.rs
- crates/jj-store-server/tests/capture_management/server_settings.rs
- crates/jj-store-server/tests/local_installation.rs
- crates/jj-store-server/tests/remote_agent_configuration.rs
- crates/jj-store-cli/src/server_commands.rs
- crates/jj-store-cli/tests/server_executable.rs
- web/src/lib/controller/production-local-configuration.ts
- web/src/lib/controller/server-agent-administration.svelte.ts
- web/src/lib/controller/server-settings.svelte.ts
- web/src/lib/api/generated.ts
- web/src/lib/ui/store-application/StoreApplication.svelte
- web/src/lib/ui/store-settings/StoreConfigurationEditor.svelte
- web/src/lib/ui/store-settings/StoreDeploymentConfiguration.svelte
- web/src/lib/ui/store-settings/StoreRemoteAgentSettings.svelte
- web/src/lib/ui/store-settings/StoreServiceSettings.svelte
- web/src/lib/ui/store-settings/StoreSettings.svelte
- web/src/lib/ui/store-settings/StoreSettingsNavigation.svelte
- web/src/lib/ui/store-settings/StoreSettingsPage.svelte
- web/tests/vite/server-agent-administration.test.ts
- catalog/components/store-application/SettingsNavigation.stories.svelte
- catalog/components/store-application/StoreServerSettings.stories.svelte
- catalog/fixtures/ServerAgentAdministrationFixture.svelte
- catalog/fixtures/ServerSettingsFixture.svelte
- Dockerfile
- .github/workflows/publish-main-image.yml
- .github/workflows/publish-release.yml
- scripts/release-archive.mjs
- scripts/container-acceptance.py
- scripts/image-workflows.test.mjs
- scripts/release.test.mjs
- schemas/openapi.json
- .changeset/hosted-agent-settings-parity.md
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/contracts/compatibility/01-compatibility-and-release.md
- spec/src/current/contracts/mutations/24-remote-agent-authority.md
- spec/src/current/governance/spec-governance.md
- spec/src/current/contracts/ui/40-server-switcher.md
- spec/src/current/contracts/api/30-installation-configuration-editing.md
- spec/src/current/contracts/api/45-remote-connections-and-agents.md
- spec/src/current/contracts/cli/23-app-managed-operational-configuration.md
- spec/src/current/contracts/cli/38-remote-agent-configuration.md
- spec/src/current/contracts/security/12-remote-connections-and-agents.md
- spec/src/current/contracts/architecture/33-hosted-rustfs-image.md
- spec/src/current/progress/M27/index.md
- spec/src/history/2026/12/02/E-HOSTED-PARITY-001/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-server/tests/local_installation.rs#hosted_initialization_is_atomic_private_and_proxy_ready
- crates/jj-store-server/tests/capture_management/server_settings.rs#authenticated_operator_edits_server_safe_settings_with_independent_authority
- crates/jj-store-server/tests/remote_agent_configuration.rs#prepared_hosted_agent_runtime_can_start_without_shared_definitions
- crates/jj-store-cli/tests/server_executable.rs#hosted_agent_overlay_requires_a_paired_runtime_and_never_persists
- scripts/release.test.mjs#container images retain the paired embedded RustFS runtime
- scripts/image-workflows.test.mjs#server images carry the paired first-party agent runtime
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
pnpm exec vitest run --config catalog/vitest.config.ts --project storybook catalog/components/store-application/SettingsNavigation.stories.svelte
```

**Notes**

The baseline passed 8 of 9 stories. The added authenticated-settings regression
failed because remote Settings exposed no Server group, Server page or Agents
page.
<!-- /run -->

<!-- run -->
### Run 2

```yaml
result: pass
failures: 0
```

```shell
pnpm exec vitest run --config catalog/vitest.config.ts --project storybook catalog/components/store-application/SettingsNavigation.stories.svelte
```

**Notes**

All 9 stories passed. Authenticated Settings now exposes Server and Agents while
Local service, Integrations and Compute stay absent.
<!-- /run -->

<!-- run -->
### Run 3

```yaml
result: pass
failures: 0
```

```shell
pnpm web:check
```

**Notes**

The isolated validation runtime reported zero Svelte errors and warnings after
the generated operator capability contract was refreshed.
<!-- /run -->

<!-- run -->
### Run 4

```yaml
result: pass
failures: 0
```

```shell
node scripts/validation.mjs run validation:rust -- check -p jj-store-service -p jj-store-server -p jj-store-http -p jj-store --locked
```

**Notes**

All affected Rust crates compiled in the managed isolated runtime. The local
managed-Cargo attempt stopped before compilation because this machine had 16.3
GiB free against the repository's 30 GiB minimum; no safety override was used.
<!-- /run -->

<!-- run -->
### Run 5

```yaml
result: pass
failures: 0
```

```shell
node scripts/validation.mjs run validation:rust -- test -p jj-store-server --test local_installation --locked hosted_initialization_is_atomic_private_and_proxy_ready -- --exact
```

**Notes**

The hosted bootstrap credential authorizes operator Admin, repository creation,
identity management, agent management and configuration management while its
plaintext remains absent from installation files.
<!-- /run -->

<!-- run -->
### Run 6

```yaml
result: pass
failures: 0
```

```shell
node scripts/validation.mjs run validation:rust -- test -p jj-store-server --test capture_management --locked 'server_settings::authenticated_operator_edits_server_safe_settings_with_independent_authority' -- --exact
```

**Notes**

Independent operator authority passed: `manage-agents` and Local callers were
denied, `manage-configuration` saved service settings, Admin saved protection,
and authenticated workflow-host editing remained denied without changing the
revision.
<!-- /run -->

<!-- run -->
### Run 7

```yaml
result: pass
failures: 0
```

```shell
node scripts/validation.mjs run validation:rust -- test -p jj-store-server --test remote_agent_configuration --locked prepared_hosted_agent_runtime_can_start_without_shared_definitions -- --exact
node scripts/validation.mjs run validation:rust -- test -p jj-store --test server_executable --locked hosted_agent_overlay_requires_a_paired_runtime_and_never_persists -- --exact
```

**Notes**

An empty hosted agent definition list is valid. A partial executable overlay
fails closed; the paired overlay reaches ordinary server preparation and never
persists either executable path into mounted configuration.
<!-- /run -->

<!-- run -->
### Run 8

```yaml
result: pass
failures: 0
```

```shell
pnpm contracts:check
```

**Notes**

Generated OpenAPI and TypeScript artifacts matched the Rust source; 300 actual
HTTP/SSE responses conformed and all 9 contract tests passed.
<!-- /run -->

<!-- run -->
### Run 9

```yaml
result: pass
failures: 0
```

```shell
pnpm exec vitest run --config catalog/vitest.config.ts --project catalog-unit web/tests/vite/server-agent-administration.test.ts
node --test scripts/release.test.mjs scripts/image-workflows.test.mjs scripts/ci-workflows.test.mjs
```

**Notes**

All 9 agent-administration controller tests and all 25 release/image/workflow
tests passed. Rolling and versioned payloads include both first-party agent
executables; stale distroless/hosted-state test expectations were corrected to
the current image contract.
<!-- /run -->

<!-- run -->
### Run 10

```yaml
result: pass
failures: 0
```

```shell
pnpm exec vitest run --config catalog/vitest.config.ts --project storybook catalog/components/store-application/SettingsNavigation.stories.svelte catalog/components/store-application/StoreServerSettings.stories.svelte
```

**Notes**

All 26 focused Settings stories passed. Authenticated navigation exercised the
Server overview, limits and launch tabs and kept workflow host controls absent;
the operator fixture proved editable server service limits rather than only the
new navigation labels.
<!-- /run -->

<!-- run -->
### Run 11

```yaml
result: pass
failures: 0
```

```shell
node scripts/validation.mjs run validation:rust -- test -p jj-store-server --test capture_management --locked 'server_settings::authenticated_operator_edits_server_safe_settings_with_independent_authority' -- --exact
```

**Notes**

The exact operator-settings regression passed after the response boundary was
hardened to omit local workflow configuration, runtime and inventory values.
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

jj-store 0.2.0; @lapismd/spec-validator 0.2.1; Rust 1.99.0 in the
repository validation image; Vitest 5.1.2; Svelte 5.57.3.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Format-2 server TOML, operator policy, version-1 JSON HTTP API, generated
OpenAPI/TypeScript, Svelte 5 UI, GitHub Actions YAML and OCI image payload.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

This cross-layer slice makes authenticated deployments expose the server-safe
Server and Agents Settings surfaces already available to local administrators.
It adds independent operator configuration authority, aggregate hosted Admin,
an ephemeral first-party agent executable overlay and complete rolling/release
payloads. Local workflow hosts, filesystem pickers, Integrations, device Compute
and independent repository/execution grants stay unchanged.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Commit and push the exact change, follow required CI, then publish/redeploy the
qualified image and run live authenticated Server, Agents and reload acceptance.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-SEC-009, JST-API-001/011, JST-CLI-005, JST-UI-022 and JST-ARCH-005 now define hosted-safe Settings parity, independent configuration authority and bundled first-party agent tooling.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M27 remains In progress; this focused parity slice does not qualify cold published images, live deployment, Linux real-storage, other providers, desktop delivery or visual approval.

```
<!-- /evidence-field -->

