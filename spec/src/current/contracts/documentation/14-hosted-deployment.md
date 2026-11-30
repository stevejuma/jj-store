# Hosted deployment documentation

E-HOSTED-IMAGE-001 applies JST-DOC-002/003 to the first-party Coolify profile.
The hosted guide and generated CLI references describe atomic empty-volume
initialization, installation-owned loopback RustFS, the durable `/data` volume,
external HTTPS termination and browser-session restoration. They distinguish the
operator token from repository sign-in and keep certificate issuance,
forwarded-header authority, independently verified remote backup and offline
restore outside the image's primary-storage contract.

The Coolify guide also gives the exact Wrangler bucket-creation commands, the
bucket-scoped R2 credential boundary, complete `JJ_STORE_BACKUP_*` environment
mapping and an offline restore drill. It states that Wrangler bucket creation
does not issue the long-lived S3 key pair, that backup status is target-level,
and that the server must be stopped before restore acquires the installation
lock. No example exposes a credential, publishes RustFS or makes R2 primary.

Documentation closure requires the complete offline Mermaid render, generated
command references and strict link/anchor build. Passing documentation does not
qualify either image architecture, live Coolify routing or an R2 recovery point.
