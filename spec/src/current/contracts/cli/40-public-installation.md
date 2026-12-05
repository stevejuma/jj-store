# Public installation commands

JST-CLI-002/JST-CLI-004 govern distribution of `jj-store` and `jj-store-jj`.
`cargo install jj-store --locked` installs both executables and preserves an
existing upstream `jj`. Command families and native semantics remain unchanged.
Paired executable discovery uses the collision-safe client from the same bundle.
Cargo installations provide binaries; complete downloadable archives
additionally provide UI/Help and the separate embedded RustFS helper.
Installation paths and state paths remain explicit and private. Optional jj-acp
is separately installed.

`jj-store init --hosted` creates an authenticated format-2 installation for a
declared public HTTPS origin while binding the application to a private HTTP
listener behind an external reverse proxy. It admits only embedded native RustFS
storage and requires the operator credential once; persisted state keeps only
its verifier. `jj-store serve-hosted` is the container entry point. It
initializes an empty `/data/jj-store` root from `JJ_STORE_PUBLIC_URL` and
`JJ_STORE_OPERATOR_TOKEN`, then refuses partial or mismatched existing state and
reuses a complete installation without the plaintext operator credential. These
commands do not provision certificates, publish the RustFS port or treat an
unverified remote object copy as primary storage.

The container's private hidden healthcheck command loads the retained hosted
configuration and probes its configured listener through loopback with the
public Host, Origin and protocol header. It follows no redirect, sends no
credential, bounds the bootstrap response and succeeds only for authenticated
mode with ready storage. It is an image-runtime implementation detail and does
not expand the documented public administration command surface.

M32 persistence extraction preserves JST-CLI-002/JST-CLI-004 command and paired
executable contracts. CLI and server source-evidence consumers use the shared
full-reference JJ decoder; structural Git admission alone cannot qualify source
anchors. Local provenance, review, WorkStore and collaboration command families
retain their existing request identities, receipts and serialized output.

E-CLI-GIT-CRATES-001 keeps crates.io publication to the jj-store command and the
crates it links. jj-history-service, jj-vault, tauri-plugin-jj-store, and
jj-store-embedded-rustfs stay git-only.
