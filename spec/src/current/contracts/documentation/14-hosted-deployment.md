# Hosted deployment documentation

E-HOSTED-IMAGE-001 applies JST-DOC-002/003 to the first-party Coolify profile.
The hosted guide and generated CLI references describe atomic empty-volume
initialization, installation-owned loopback RustFS, the durable `/data` volume,
external HTTPS termination and browser-session restoration. They distinguish the
operator token from repository sign-in and keep certificate issuance,
forwarded-header authority, independently verified remote backup and offline
restore outside the image's primary-storage contract.

The hosted guide describes token login as bootstrap/recovery and passkey login
as an additive browser option after authenticated registration in Personal →
Security. Passkeys use the exact HTTPS `public_url`, are private instance state
outside repository/R2 backup authority and issue the same opaque browser
session. Non-HTTPS public origins retain token login but do not advertise
passkeys; Coolify remains responsible for public TLS while the image accepts
private HTTP from its proxy.

Browser reload guidance MUST describe an expired HttpOnly session cookie as a
recoverable login transition. An exact `session_expired` bootstrap response
expires the cookie through the same-origin logout route, retries bootstrap once
and then presents token/passkey login without a bearer header. Other bootstrap
errors remain fail closed and MUST NOT trigger an unbounded retry loop.

Hosted operator guidance MAY use one explicitly granted operator Admin bearer
for repository creation, identity, agent and runtime-configuration management.
It MUST still grant repository Admin separately and describe that neither server
role exposes LocalTrusted filesystem, device or process operations.

The Coolify guide also gives the exact Wrangler bucket-creation commands, the
bucket-scoped R2 credential boundary, complete `JJ_STORE_BACKUP_*` environment
mapping and an offline restore drill. It states that Wrangler bucket creation
does not issue the long-lived S3 key pair, that backup status is target-level,
and that the server must be stopped before restore acquires the installation
lock. No example exposes a credential, publishes RustFS or makes R2 primary.

For a legacy external-R2 primary, the guide requires a non-destructive cutover:
stop and retain the pinned legacy image and volume, run the bounded offline
`backup create` command against that unchanged configuration, initialize and
restore into a separate empty RustFS-primary `/data` volume, register the same
repository identity and name, and only then switch proxy routing. Examples pass
primary and backup credentials through the environment, never command arguments.
Rollback reattaches the untouched legacy volume and image rather than rewriting
either volume in place.

E-HOSTED-HISTORY-PREVIEW-CANCEL-001/002 apply JST-DOC-002 to failed-preview
eviction and its regression timing. Server configuration, environment,
lifecycle, public CLI syntax and deployment guidance remain unchanged. This
documentation review does not replace the retained rebuilt-CLI and restarted
native-service qualification against real RustFS.

Documentation closure requires the complete offline Mermaid render, generated
command references and strict link/anchor build. Passing documentation does not
qualify either image architecture, live Coolify routing or an R2 recovery point.
