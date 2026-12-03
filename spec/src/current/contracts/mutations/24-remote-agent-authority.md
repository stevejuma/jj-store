# Remote execution authority

Under JST-MUT-001, the operator configuration editor is independent of
repository mutation authority. Fresh `manage-agents` permission guards
conditional replacement of private `remote_agents` configuration; effective
execution definitions change only on restart. Identity enrollment still requires
`manage-identities`. Neither role grants repository or agent execution access.
An explicitly granted operator `admin` permission satisfies `manage-agents`,
`manage-identities`, `manage-configuration` and `create-repository` checks for
the same authenticated server. It remains independent of repository Admin and
never substitutes for LocalTrusted filesystem, device or process authority.

Explicit repository Write onboarding delegates to native token administration:
current repository Admin, an enrolled matching principal/token, an exact
expected native snapshot and the original request identity remain required.
Status reads the original receipt without resubmitting a grant. A committed
receipt may repair the derived token-candidate index; it cannot substitute for
manifest selection. Unknown publication or post-publication authorization loss
remains recoverable against that exact intent. Configuration recovery compares
saved state with the original conditional intent before any new save.

JST-API-011 retains JST-MUT-001 semantic publication policy. The service exposes
owned connection and remote-execution interfaces; inference/controller transport
does not enter storage, model or WAL. Native repository mutations and
publication use the initiating caller's current authority, never a LocalTrusted
administrator fallback. Bound read/stream continuation and receipt recovery also
reauthorize.

E-HOSTED-PARITY-001 adds no repository mutation shortcut. Operator server
settings conditionally replace only service, protection or replication fields;
operator agent settings conditionally replace only private runtime definitions.
Every repository grant, execution launch and native publication still requires
its independent current authority and original request identity.

JST-MUT-001 configuration reload retains native manifest CAS as publication
authority. A shared publication lease serializes protection-policy replacement
with in-flight native/application publication. Old read pins remain valid; new
publications validate against current protection. Reload receipts are private
installation state, never repository authority. Remote allowlist changes reach
existing delegation leases, including tools, streams and publication. Existing
sessions retain captured runtime definitions; new launches use loaded defaults.
