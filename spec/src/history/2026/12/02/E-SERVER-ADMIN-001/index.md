---
schema: 1
id: E-SERVER-ADMIN-001
---

# E-SERVER-ADMIN-001

<!-- evidence-field:id markdown -->
## Id

E-SERVER-ADMIN-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M27
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-SEC-001
- JST-SEC-009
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

- crates/jj-store-service/src/auth.rs
- crates/jj-store-service/tests/authorization.rs
- crates/jj-store-cli/src/server_commands.rs
- crates/jj-store-cli/help/server-operator.md
- docs/cli/server-operator.md
- docs/site/cli/jj-store.md
- docs/site/reference/security.md
- docs/maintenance/coverage.json
- spec/src/current/contracts/security/02-requirements.md
- spec/src/current/contracts/security/12-remote-connections-and-agents.md
- spec/src/current/contracts/api/30-installation-configuration-editing.md
- spec/src/current/contracts/cli/38-remote-agent-configuration.md
- spec/src/current/contracts/documentation/14-hosted-deployment.md
- spec/src/current/contracts/mutations/24-remote-agent-authority.md
- spec/src/current/progress/M27/index.md
- spec/src/current/progress/M27/history/M27/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-service/tests/authorization.rs#operator_admin_aggregates_remote_operator_capabilities_without_repository_access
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
pnpm dev:cargo -- test --locked -p jj-store-service --test authorization operator_admin_aggregates_remote_operator_capabilities_without_repository_access -- --exact
```

**Notes**

The managed Cargo preflight stopped before compilation because free disk space
was below its 30 GiB reserve. The only 4.8 GiB eligible target was actively held
open by the unrelated running Docker Desktop VM and local Lapis server, so it was
preserved. Run 2 subsequently completed the exact regression in the isolated
repository validation target.
<!-- /run -->

<!-- run -->
### Run 2

```yaml
result: pass
failures: 0
```

```shell
pnpm validation:rust -- test --locked -p jj-store-service --test authorization operator_admin_aggregates_remote_operator_capabilities_without_repository_access -- --exact
```

**Notes**

The isolated repository validation target compiled the service regression and
passed 1 test with 11 filtered out.
<!-- /run -->

<!-- run -->
### Run 3

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
pnpm validation:rust -- check --locked -p jj-store-service -p jj-store-cli
```

**Notes**

The command stopped before checking because the CLI package is named `jj-store`,
not `jj-store-cli`; Run 4 uses the correct package identity.
<!-- /run -->

<!-- run -->
### Run 4

```yaml
result: pass
failures: 0
```

```shell
pnpm validation:rust -- check --locked -p jj-store-service -p jj-store
```
<!-- /run -->

<!-- run -->
### Run 5

```yaml
result: pass
failures: 0
```

```shell
pnpm spec:validate
```

**Notes**

Passed 8 validators across 4,812 chapters and 213 requirements.
<!-- /run -->

<!-- run -->
### Run 6

```yaml
result: pass
failures: 0
```

```shell
pnpm spec:first
```

**Notes**

Passed 8 protected files against 6 mapped canonical chapters.
<!-- /run -->

<!-- run -->
### Run 7

```yaml
result: pass
failures: 0
```

```shell
pnpm docs:check
```

**Notes**

Rendered 9 Mermaid diagrams in light and dark without network access and built
145 documentation files with links and anchors valid.
<!-- /run -->

<!-- run -->
### Run 8

```yaml
result: pass
failures: 0
```

```shell
pnpm dev:cargo -- fmt --all
```
<!-- /run -->

<!-- run -->
### Run 9

```yaml
result: pass
failures: 0
```

```shell
pnpm check:progress
```

**Notes**

Passed 190 tasks and 1,111 evidence records.
<!-- /run -->

<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Deploy the verified image and grant the existing browser credential operator Admin separately from its repository Admin grant.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

jj-store 0.2.0 source; operator policy format 1 retained.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Operator policy format 1 is retained. The existing `admin` permission encoding
becomes valid in operator scope; repository and operator verifiers remain
scope-bound and non-portable.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Add an explicit operator-scoped Admin grant that satisfies repository creation,
identity, agent and runtime-configuration administration. The same bearer may
receive a separate repository Admin grant without either policy implying the
other. Authenticated deployments do not acquire LocalTrusted filesystem, device
or process authority.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Merge and publish the image, then grant the deployed jj.ju.ma browser credential
operator Admin and verify all remote administration endpoints after a session
reload.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-SEC-001 now admits an explicit operator-scoped Admin aggregate while
  retaining independent repository grants and the LocalTrusted boundary. The
  M27 security, configuration and CLI chapters define its bounded authority.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M27 remains In progress. This administration usability slice does not
  qualify the outstanding Linux real-storage, desktop delivery, provider or
  visual gates.
```
<!-- /evidence-field -->
