# Remote connections and agent execution (M27)

## Requirements

| ID          | Requirement                                                                                                                                                                                                                                                                                                                                          |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| JST-SEC-009 | Saved remote connections MUST remain device-owned hints outside checkouts. Only LocalTrusted Admin may manage the bounded gateway. Each remote request MUST bind a registered HTTPS origin, verified installation identity and memory-only caller credential; redirects, arbitrary proxy targets and forwarded LocalTrusted authority are forbidden. |

Local remains the first-use default. Saved selection and destinations are public
device preferences, never credentials. Explicit links win over root restoration.
Unknown connection IDs and installation identity changes require visible
recovery; they never silently target Local. Browser sign-out destroys protected
connection state. Switching pauses its readers without stopping a remote job.

The gateway creates ordinary authenticated server-to-server requests to a fixed
registered origin. It does not relax browser CSP, CORS, Host/Origin admission or
remote authorization. It accepts only supported public API methods and paths;
remote local-management routes, cookies, redirects and arbitrary headers are
refused. Source and response bodies, connections and stream lifetimes are
bounded. Tokens and ephemeral connection handles never enter persisted metadata
or URLs.

Gateway freshness uses the remote's registered origin for its WebSocket Origin
header, its retained installation fence and the existing first-frame bearer
handshake. The local browser's Origin, cookies and LocalTrusted authority are
never forwarded. Production two-instance acceptance must exercise this admission
path; a permissive transport fixture cannot qualify it.

Remote agents are disabled by default and configured by operators. Execution is
for trusted collaborators, not hostile-user OS isolation. Model/tool
definitions, secrets, installs and machine-wide lifecycle remain
administrator-controlled. Native repositories already present on the remote
server and existing WorkStore homes are the initial profile. Personal
provisioning and Git transfer are deferred.

The separate operator editors require fresh `manage-agents` authorization for
agent reads/saves and fresh `manage-configuration` authorization for server-safe
operational reads/saves, including before file replacement and response
delivery. They expose no local-management API. `manage-identities`, repository
Admin and execution permission cannot authorize either independent editor.
Workflow hosts and launch-owned infrastructure remain local-only. Sharing is a
saved principal allowlist, with explicit saved-runtime reload made visible. The
fixed-origin gateway admits these bounded operator endpoints and existing
identity administration; capability discovery checks the operator credential
directly without making directory enrollment an authorization prerequisite.

The hosted bootstrap credential and any explicitly provisioned operator-scoped
Admin credential aggregate `create-repository`, `manage-identities`,
`manage-agents` and `manage-configuration`. The aggregate remains independent
from repository Admin: a bearer credential used for both roles requires separate
grants in the operator and repository policies. It does not expose LocalTrusted
connection, filesystem, process or device-management APIs to an authenticated
deployment.

Installation token bindings select the caller. Repository token grants must name
the same principal. Profiles and avatars are presentation, not authorization.
Sessions, permission decisions, requests, receipts and streams belong to that
caller; published conversation history follows the home's repository readers.
Native workspace access is delegated to the caller at current permission,
limited to admitted repositories. A revoked/expired grant cannot dispatch or
publish. Restart and transport failure preserve unknown outcomes and never
replay prompts.

Qualification covers Linux and macOS independently. Source, fixture and browser
passes do not replace cold installed-runtime and real-storage acceptance.

Runtime reload requires fresh, independent `manage-configuration` operator
authority, or LocalTrusted Admin. A `manage-agents` operator can reload only
remote-agent definitions/sharing. Requests and outcomes remain principal-bound;
revocation denies subsequent observation and activation. Infrastructure changes
fail preflight. Saved revision checks and retained receipts prevent blind retry
after an unknown result; no endpoint stops or restarts the server host.
