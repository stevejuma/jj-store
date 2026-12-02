# Requirements

| ID          | Requirement                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| JST-SEC-001 | RPC and HTTP MUST authenticate one principal model with revocable repository-scoped read/write/admin tokens and separate operator-scoped server capabilities. Operator Admin MAY aggregate every remote server capability, but MUST remain independently granted from repository Admin and MUST NOT acquire LocalTrusted filesystem or host authority.                                                                                                                                                                                              |
| JST-SEC-002 | Production credentials MUST remain outside checkouts; an explicit owner-only development fixture MAY use an ignored `.local` subtree, while servers MUST retain token verifiers, CLI credentials MUST use the OS credential facility or automation environment, and browsers MUST exchange a memory-only Bearer credential or registered passkey for an opaque Secure, HttpOnly, SameSite=Strict session rather than retaining bearer material.                                                                                                     |
| JST-SEC-003 | Authorization MUST precede every object, historical, staging, search, preview, and publication request; knowledge of an object ID MUST NOT grant access.                                                                                                                                                                                                                                                                                                                                                                                            |
| JST-SEC-004 | Shared deployments MUST use TLS, either on the application listener or at an explicitly configured reverse proxy in front of its HTTP listener. Proxy termination MUST require authenticated access and an HTTPS public origin, preserve exact configured Host/Origin admission, and MUST NOT derive authority from `Forwarded` or `X-Forwarded-*`; unauthenticated operation MUST require an explicit restricted-loopback development setting.                                                                                                     |
| JST-SEC-005 | Server operations MUST NOT execute repository hooks, arbitrary programs, editors, or merge tools; only explicitly admitted, fixed OS folder-dialog helpers MAY run for local folder selection; paths, bodies, queries, and work queues MUST have explicit limits.                                                                                                                                                                                                                                                                                   |
| JST-SEC-006 | LocalTrusted MUST accept only verified local peers, assign stable installation principals, and protect every browser route with exact loopback authority, origin, fetch-metadata, protocol-version, method, and media-type checks. Authenticated browser admission MUST retain exact configured authority/origin checks, reject bearer/cookie ambiguity, resolve only encrypted server-side sessions, use bounded single-use expiring WebAuthn ceremonies, reauthorize a passkey's bound token at login and fail closed after expiry or revocation. |
| JST-SEC-007 | Authenticated discovery MUST derive candidates from a token ID without treating that index as authority, reauthorize the full token against every current repository policy, preserve independent permission, expiry and revocation per repository, and reveal no repository for a forged secret.                                                                                                                                                                                                                                                   |
| JST-SEC-008 | Installation profile and emoji mutations MUST authenticate a server-owned token binding or the admitted LocalTrusted administrator; repository-selected principal IDs MUST NOT authorize personal metadata edits. Private email and token verifiers MUST never appear in public projections. Identity provisioning MUST require the independent manage-identities operator capability.                                                                                                                                                              |

For M25 ChatGPT-plan authentication, JST-SEC-005 additionally admits the fixed
macOS system-browser opener with an application-built OpenAI authorization URL
containing no tokens. Repository data cannot select its executable or URL.
JST-SEC-002/JST-SEC-006 retain Keychain custody and exact application admission;
the separate loopback callback requires state, nonce and PKCE validation.

For M28, JST-SEC-005 additionally admits the separately configured workflow host
role. Only its named operator executors may start processes; ordinary storage,
publication and replication import never execute repository hooks. Reporting
requires host admission and exact attempt ownership (JST-WF-004/JST-WF-006).

The public server container under JST-ARCH-005 qualifies authenticated TLS with
external RustFS, non-root ownership and explicit private installation volumes.
It cannot expose LocalTrusted authority or execute unadmitted programs.

Authenticated first-party browser sessions use the `__Host-jj-store-session`
cookie and never serialize the underlying repository credential into browser
storage or WebSocket hello frames. Login proves current repository discovery
before creating a seven-day session, rotates any presented session, and logout
revokes its encrypted server-side record. Bearer HTTP and CLI clients remain
supported independently; presenting both forms is denied.

Passkeys are an additive first-party browser authenticator for secure public
origins and `http://localhost`, not a new authorization principal. Registration
requires an admitted session and stores the WebAuthn public credential, bounded
label, token ID and AES-256-GCM encrypted bearer binding in owner-only
installation state outside repositories. Authentication resolves that binding,
performs current discovery/authorization and creates the ordinary seven-day
session. The five-minute challenge state is memory-only, bounded and single-use;
restart invalidates it. Token expiry/revocation remains authoritative. Token
login stays available for bootstrap and recovery, and passkey storage is not
part of repository/R2 backup authority.
