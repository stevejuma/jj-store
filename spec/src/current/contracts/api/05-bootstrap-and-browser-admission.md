# Bootstrap and browser admission

`GET /v1/bootstrap` precedes repository UI and returns access mode, public
capabilities and authoritative-storage readiness. Repository discovery is a
separate bounded `GET /v1/repositories` request. LocalTrusted returns the
identity-bound installation catalog; authenticated mode accepts one Bearer
credential, narrows by its public token ID and reauthorizes every candidate
against current repository authority. Backup status reports only target name,
driver, bounded transfer progress and the last verified repository/epoch/WAL
position, complete head set and verification time. It reads live worker state on
each bootstrap request and never contains an endpoint, bucket, object key or
credential. Discovery metadata and backup status never confer repository access.
The in-process backup-status capability exposes explicit emptiness alongside its
bounded length and snapshot; all three observe the same current worker set, and
an installation with no configured backup targets remains a valid empty set.

Every `/v1` request supplies `X-JJ-Store-Protocol: 1`. The server validates the
configured literal loopback authority, rejects forwarded-host trust, null or
cross-origin browser requests, cross-site Fetch Metadata and method overrides,
and accepts only endpoint-specific JSON or binary request media types. SSE uses
the same authority, origin, protocol and access checks. LocalTrusted rejects a
Bearer header and binds the installation HTTP principal. Authenticated discovery
and repository requests accept either the same manual bearer credential or the
opaque browser session derived from it. `POST /v1/session` proves discovery,
rotates an existing session and sets only a Secure, HttpOnly, SameSite=Strict
cookie; `GET /v1/session` restores authenticated browser state after reload and
`POST /v1/session/logout` revokes and expires it. Browser storage retains only a
non-credential sentinel, WebSocket hello frames omit the token, and simultaneous
Bearer and cookie authentication fails closed. OpenAPI declares both schemes
without promising an unauthenticated public listener.

When authenticated bootstrap rejects a presented opaque session as expired or
revoked with `session_expired`, the first-party browser issues the existing
logout request to expire that HttpOnly cookie, retries bootstrap exactly once
and continues through the ordinary unauthenticated session check to the token
and passkey login presentation. It never asks the user to delete browser data,
never sends bearer material during recovery and never retries another bootstrap
failure or loops when the bounded retry fails.

Authenticated HTTPS deployments and authenticated `http://localhost` origins add
WebAuthn passkeys without removing token login. Authentication start/finish is
public within the existing exact Host/Origin/protocol/media admission;
successful finish resolves the passkey's encrypted server-side bearer binding,
re-runs current repository discovery and issues the same opaque session cookie.
Registration start/finish, list and revoke require an existing browser session
and are scoped to its token ID. Challenges are bounded, memory-only, single-use
and expire after five minutes. Passkey records, labels and encrypted credential
bindings are private installation state outside repositories; no passkey route
returns bearer material. Non-secure non-localhost origins advertise passkeys as
unavailable while retaining token login.

Review thread summaries include optional root-pinned presentation with creation
actor/time, last accepted event time and a nullable current-comment excerpt.
Repository directory presentation composes existing snapshot, log, WorkStore
browse and ReviewStore page contracts with separate authorization and bounded
pages; it never adds persisted discovery ownership or reconciles operation
heads.

The Settings presentation composes only existing bootstrap, repository
discovery, capabilities, snapshot, search-status and index-task contracts. The
repository body-header Settings action opens scoped settings over the already
connected repository. JST-API-005/008 remain unchanged: the action adds no
repository-open request, endpoint, authorization or server-persisted route and
retains the exact selected snapshot and code context. The production controller
retains each discovered repository's effective permission and exposes the
already captured capabilities and snapshot authority to presentation. Search
status is requested only when search is advertised, and its failure does not
replace repository content or connection state. Index preparation submits the
operation reported by an index-lag response when present, otherwise the
explicitly selected snapshot operation; concurrent unselected heads cannot start
a task. Repository switching, disconnection and revocation close the source
session, abort outstanding requests and clear this settings projection. This UI
adds no server route, schema or generated contract.

The sidebar Add project action uses the existing permission-gated WorkStore
create dialog and home selector. Sidebar repository-add actions reuse the same
LocalTrusted folder manager as Projects and preserve explicit Inspect/Add and
pending registration identities. Activity row navigation uses the existing hash
route with the row's repository, operation and complete commit/change IDs.
Parent-task and picker indicators use already loaded metadata. These changes add
no transport or persistence contract.

Projects header Add-menu dispatch and repository dialogs reuse the existing
local-folder registration and WorkStore set_repository contracts. The local
registration manager remains alive outside the transient menu. Moving link
selection into a dialog retains picker/manual full-ID selection, permission and
version gates, pending request identity and receipt recovery; accepted metadata
refresh closes a successfully linked dialog. Settings-style form composition
changes presentation only and adds no request or persistence format.

The transient destination consumes the shell's existing compact state so a
collapsed desktop rail exposes Back and each settings section as labelled icon
controls while keeping section selection and repository authority unchanged.
Settings page titles and section icons precede subsection tabs in the content
navigation; capability-gated refresh actions sit at its far right as labelled
icon buttons with tooltips. Back remains in the sidebar. Settings content has no
extra top padding, and action groups stack with equal-width buttons except on
Appearance. These layout choices preserve controller drafts and action guards.
The centered Settings repository picker composes the existing discovery list and
repository-open action, using a compact ghost trigger. It requires explicit
selection from Projects, retains the Settings section across a switch, avoids
reopening the current repository and blocks switching while drafts or pending
work would be lost. The selected repository and Settings refresh use existing
controller transitions; no new server route or generated contract is introduced.
The Repository empty-state picker uses that same transition and guarded
discovery list. Until its route explicitly selects the displayed repository, the
page hides repository details and subsection actions. Repository-type chips use
the retained native/Git-backed profile and grant no additional authority.
Settings identifiers use public Design Core CopyableValue with complete native
values unchanged; abbreviation affects display only. Repository, Search
generation and Sync frontier values share this control. The sidebar Back action
restores the retained application route. Global section/tab URLs and validated
device-only startup restoration follow JST-UI-012 and add no server persistence.
Overview insets, full-width file editor tokens, a stationary review header and
native record Copy submenus are presentation-only. Clipboard values, read
sessions, routes, capabilities and publication callbacks retain their existing
contracts; these layouts add no request or generated schema. Compact header
insets and Source syntax highlighting remain presentation-only; recorded and
draft bytes, safe Markdown previews and edit publication are unchanged.
Highlighting uses detected filename languages and static token styles under the
existing production asset policy.

M26 advertises `installation_directory` only for object-backed installations.
The /v1/directory family shares protocol, authority and browser admission and
uses an independent installation caller binding. Enrolled tokens with no repo
grant receive an empty repository discovery page and can edit personal settings.
Identity administration requires manage-identities operator authorization. The
profile/library projections and media responses remain bounded, no-store and
reauthorized; private email is absent from shared profile data.

Directory avatar and custom emoji sources use the personal binary
`POST /v1/directory/image-uploads/{request_id}` route. Admission requires
`application/octet-stream` and an admitted identity before consuming at most 20
MiB. The receipt selects bounded normalized media; using it in a profile or
emoji still requires a separate conditional save. Existing browser origin,
protocol, response and command-status boundaries are retained.
