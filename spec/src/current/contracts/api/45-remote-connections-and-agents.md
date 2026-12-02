# Remote application connections

## Requirements

| ID          | Requirement                                                                                                                                                                                                                  |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| JST-API-011 | Authenticated agent APIs MUST enforce a configured agent/principal allowlist, caller-owned execution identities and independent current native repository permissions, including streaming, queued dispatch and publication. |

JST-API-011 adds installation identity and connection/execution capabilities to
bootstrap. LocalTrusted connection APIs expose a bounded saved registry,
memory-only connection sessions and a fixed-origin public API gateway, including
binary transfers and authenticated activity streams. These capabilities never
make local-management routes remotely callable.

Authenticated agent routes project allowed agent summaries and caller-owned
conversations, commands, original outcomes and bounded activity. Existing
LocalTrusted routes retain their contracts. Client-supplied principals, paths,
executables, secrets and runtime definitions cannot select execution authority.
Current installation identity admission, per-agent permission and independent
repository grants govern every operation. Unknown outcomes retain their request.

Separate `/v1/operator/access`, `/v1/operator/agents` and
`/v1/operator/settings` endpoints discover operator capabilities and read or
conditionally save agent or server-safe operational configuration. They use the
freshly loaded operator policy and never infer privilege from repository or
directory membership; capability discovery validates the operator credential
directly and does not require directory enrollment. Agent configuration replies
require `manage-agents`. Server settings require `manage-configuration` and
exclude local workflow-host and launch-owned infrastructure fields. The
enrolled-principal picker exposes principal IDs and authorized public profiles,
not token verifiers or secrets. Saves bind the exact file revision, preserve
unrelated sections and report restart/reload requirements. Unknown saves retain
the original revision and intent; recovery reads saved state before any further
save.

Repository `/agent-access` and `/agent-access/status` expose the existing native
token administration for explicit Write onboarding. They require current
repository Admin, an enrolled credential bound to the specified principal, the
exact expected native snapshot and retained request identity. Status uses the
original complete intent. Publication remains manifest CAS; registry candidates
are updated only after a committed receipt. No token bytes enter replies,
receipts, URLs or persistent browser preferences.
