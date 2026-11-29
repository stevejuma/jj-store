# Native JJ server

Run a persistent LocalTrusted native repository service with the embedded RustFS
runtime. Start with `jj-store init --local --state-dir PATH`, then pass the
generated `PATH/server.toml` to `jj-store run`. The process stays in the
foreground and owns both the loopback browser/RPC listeners and RustFS child. No
user credential or separately installed storage service is required.

Use `jj-store help -k commands` for the command guide. Repository creation and
native client operations use the custom `jj store` command family.

An optional `web_root` configuration field serves a prebuilt browser bundle from
the same origin. It is resolved relative to the configuration file. See
[Repository browser](../browser.md) for build and acceptance instructions.
Startup rejects missing, oversized or unsafe listed assets.

The first-party container runs `jj-store serve-hosted`. On an empty persistent
volume it uses `JJ_STORE_PUBLIC_URL` and `JJ_STORE_OPERATOR_TOKEN` to atomically
create an authenticated reverse-proxy profile with installation-owned embedded
RustFS. Later starts reuse the generated configuration without requiring the
plaintext operator token. The container listens on HTTP port 8080; the external
proxy owns HTTPS, preserves Host/Origin and forwards WebSocket upgrades.

Local stack workspaces also run directly through `jj-store stack`, without a
server or registration. Start with
`jj-store stack init --name NAME --target BOOKMARK` in an ordinary Git-backed JJ
workspace; use `jj-store help stack` for workspace, branch, content, conflict
and native history commands.
