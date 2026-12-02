# Installation configuration editing

JST-API-001 includes actor-free version-1 `GET /v1/local/settings` and
`POST /v1/local/settings`, advertised by `local_settings_management` only for
LocalTrusted administrators. Typed section writes cover service resource limits,
installation-wide protection rules and configured replication entries. They
require an exact saved-file revision, current installation identity and
unchanged authority infrastructure; the shared settings-file lock, bounded
regular-file read and synchronized atomic replacement apply across Search,
Agents and these sections. Only the selected section is replaced. Saved and
loaded-effective values are distinct; saving starts no worker, contacts no peer
and publishes no repository state. Lost acknowledgement remains unknown until
fresh observation. Credential references are names or paths; credential values
are never read or accepted. Deployment/identity/storage paths and deferred
backup configuration are exposed as read-only inventory with their lifecycle or
migration reason. They are not generic TOML or filesystem editing capabilities.

Authenticated deployments add actor-free version-1 `GET /v1/operator/settings`
and `POST /v1/operator/settings`. Each request resolves the presented bearer or
browser-session credential against the freshly loaded operator policy and
requires `manage-configuration`; capability discovery does not require prior
directory enrollment. The same bounded revision, shared-file lock, regular-file
validation and section-only replacement apply. Operators may read/save service
limits, installation protection and repository replication, but cannot edit
workflow hosts or launch-owned access, listener, TLS, identity, storage,
credential or executable paths. Repository Admin, `manage-agents` and
`manage-identities` do not imply this capability; operator Admin aggregates it.

Search configuration also includes bounded polling, timeout and snapshot
interval fields. Its existing conditional save and explicit Apply worker
replacement activate these fields with the other search configuration.

E-SETTINGS-REFRESH-001 retains JST-API-001/004 configuration, admission and
authorization contracts. Repository cards, action footers, tab styling and the
bounded content Scroll Area are client presentation only. Existing conditional
saves, explicit activation requirements, stale-response rejection and exact
pending request identities are unchanged; no API or persisted format is added.

E-NUMERIC-SETTINGS-001 and E-DEPENDENCY-AUTOMATION-011 retain JST-API-001/004
canonical integer units, ranges, conditional save and authorization contracts.
Repository numeric units, accessible current-unit names and per-field Reset
modify draft presentation only. Search Save/Apply and Sync
save/explicit-activation semantics, request identities and configuration formats
remain unchanged; invalid converted drafts cannot be silently rounded into valid
saves.

## Runtime reload

JST-API-001 adds a typed, permission-scoped saved-configuration reload and
original-outcome observation. A reload carries a stable request ID, exact saved
revision and explicit domains. It never saves drafts, changes infrastructure,
replays prompts or recreates storage/listeners. Results distinguish applied,
deferred and failed domains; effective values advance only after activation.
LocalTrusted Admin can reload supported installation domains. Authenticated
`manage-configuration` operators have independent runtime configuration
authority; operator Admin carries that authority together with the other remote
server capabilities, while `manage-agents` permits only remote-agent
configuration. None of these operator permissions grants repository or execution
access without its separate policy grant.

The workflow section includes admitted principal IDs and an optional local host
configuration with enablement, labels, permitted owners/sources, named commands,
agent setup IDs, poll interval and environment credential references. It uses
the existing revision-conditional local-settings save and workflows reload
domain. Only LocalTrusted Admin may edit or activate it; repository Write and
agent-management permissions do not acquire execution authority. Host runtime
status distinguishes disabled, idle, busy and unavailable configuration. Secret
values are never accepted in the secret-reference fields or exposed in status.

Managed workflow configuration accepts the legacy version-1 attachment document
or a version-2 execution-environment document. Version 2 omits principal, home
and source mappings; optional path/polling/owner overrides remain bounded.
Runtime status exposes the derived local native principal for explicit
admission, without exposing credentials. Save remains inactive and
revision-conditional.
