# Environment variables

Environment variables belong to the process that reads them. They are not
portable repository metadata, and changing a shell's environment does not alter
an already-running service.

| Variable                           | Consumer and purpose                                                                            |
| ---------------------------------- | ----------------------------------------------------------------------------------------------- |
| `JJ_STORE_TOKEN`                   | Custom CLI bearer credential override; takes precedence over the selected OS credential account |
| `JJ_STORE_OPERATOR_TOKEN`          | Separate repository-creation operator credential                                                |
| `JJ_STORE_PUBLIC_URL`              | HTTPS public origin used only when `serve-hosted` initializes or verifies its container profile |
| `JJ_STORE_BACKUP_ENDPOINT`         | Hosted-only private S3 endpoint for the in-memory verified-backup overlay                       |
| `JJ_STORE_BACKUP_BUCKET`           | Hosted-only private bucket for immutable verified restore points                                |
| `JJ_STORE_BACKUP_REGION`           | Hosted backup S3 region; defaults to `auto` for Cloudflare R2                                   |
| `JJ_STORE_BACKUP_ACCESS_KEY`       | Hosted backup access-key value; retained only in process memory                                 |
| `JJ_STORE_BACKUP_SECRET_KEY`       | Hosted backup secret-key value; retained only in process memory                                 |
| `JJ_STORE_BACKUP_SESSION_TOKEN`    | Optional hosted backup temporary credential                                                     |
| `JJ_STORE_BACKUP_INTERVAL_SECONDS` | Immediate-then-periodic interval; defaults to 3600 and is bounded to 1–604800                   |
| `JJ_STORE_PAGER`                   | Custom text pager command; empty or `cat` disables it                                           |
| `JJ_STORE_SEARCH_TOKEN_…`          | Names referenced by authenticated search entries; values are per-repository read credentials    |
| `JJ_STORE_REPLICATION_TOKEN_…`     | Names referenced by replication entries; values authorize the configured upstream repository    |
| `JJ_STORE_GIT_CREDENTIAL_HELPER`   | Approved Git helper choice: `none`, `osxkeychain`, `manager`, `libsecret`                       |
| `GIT_ASKPASS`, `GIT_SSH`           | Explicit absolute approved Git helper executable paths                                          |
| `GIT_SSL_CAINFO`                   | Explicit absolute CA file for applicable Git transport                                          |
| `CODEX_HOME`, `HOME`               | Default Codex capture root resolution when roots are omitted                                    |
| `CURSOR_DATA_DIR`, `HOME`          | Default Cursor CLI transcript root; Desktop uses `HOME/.cursor/projects`                        |

## Secret handling

Inject credentials from the appropriate private secret facility into the process
that needs them. Put the variable's name in configuration, not its value. Do not
place secrets in command arguments, repository files, URLs, copied logs or
browser storage. A same-origin authenticated browser holds the manual bearer
credential only long enough to exchange it for a Secure, HttpOnly session and
persists only a non-credential sentinel. Logging out revokes that server-side
session; it does not remove an inherited environment override from your shell.

The external-storage schema additionally accepts environment references for
access key, secret key and optional session token. Those belong to server-side
storage, not native repository clients. External-provider qualification remains
separate from managed local storage.

The hosted backup family is all-or-nothing for endpoint, bucket, access key and
secret key. `serve-hosted` rejects a partial family before listening. It adds a
target named `r2` only to the loaded in-memory configuration and never persists
the overlay to `server.toml`. Browser bootstrap status excludes endpoint,
bucket, object-key and credential material.

## Development-only variables

| Variable                                                                 | Purpose                                                                                           |
| ------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------- |
| `JJ_STORE_DEV_ROOT`                                                      | Explicit absolute existing development fixture root; use consistently for every lifecycle command |
| `JJ_STORE_DEV_SERVER`                                                    | Existing backend executable used by UI development mode                                           |
| `JJ_STORE_DEV_RUSTFS_RUNTIME`                                            | Explicit embedded-storage executable                                                              |
| `JJ_STORE_DEV_PORT`                                                      | UI loopback port, normally 7460                                                                   |
| `JJ_STORE_DEV_BACKEND_PORT`                                              | UI-mode backend port, normally UI port plus two                                                   |
| `JJ_STORE_DEV_BROWSER_ANNOTATIONS`                                       | Development annotation behavior; not production acceptance                                        |
| `JJ_STORE_CAPTURE_PREVIEW_ROOT`                                          | Isolated capture-preview fixture location                                                         |
| `JJ_STORE_CAPTURE_PREVIEW_PORT`, `JJ_STORE_CAPTURE_PREVIEW_BACKEND_PORT` | Capture-preview listeners                                                                         |
| `JJ_STORE_CAPTURE_CODEX`                                                 | Explicit Codex executable used by the preview harness                                             |
| `JJ_STORE_DESKTOP_DATA_DIR`                                              | Explicit development desktop data location                                                        |

Use [development commands](../contributing/development.md) rather than changing
service defaults to accommodate a temporary fixture. Test contract-capture and
fault-injection variables are internal harness interfaces and are not supported
application configuration.

## Interactive execution

`JJ_STORE_ACP_EXECUTABLE` enables the LocalTrusted agent supervisor using an
absolute harness binary supporting control version 3.
`JJ_STORE_AGENT_JJ_EXECUTABLE` selects the paired custom JJ; otherwise the
service uses its sibling `jj` executable. `JJ_STORE_AGENT_PRIVACY_CACHE`
optionally selects the privacy scanner cache outside checkouts. These are
trusted launch configuration; browser requests cannot override them. Adapters
remain separately installed and authenticated on the service PATH. See
[agent sessions](../guides/agent-execution.md).

Published containers and full release archives place `lapis-acp`, the paired
custom `jj`, and `jj-store-rustfs` beside the server. Hosted initialization uses
those owned resources by default, so remote agent administration does not depend
on a separately installed upstream JJ. The explicit executable environment
variables remain supported for qualified custom deployments and test harnesses;
changing them is launch configuration and still requires a server restart.

Full distributions stage ACP and the following helpers beside the service. These
trusted server environment variables select explicit absolute resource paths;
agent Advanced rows cannot override controller-owned names.

| Variable                              | Purpose                                                                                                                                   |
| ------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| `JJ_STORE_LOCAL_AGENT_EXECUTABLE`     | Owned Buzz-derived ACP local model agent                                                                                                  |
| `JJ_STORE_AGENT_TOOLS_EXECUTABLE`     | Permission-gated session coding helper                                                                                                    |
| `JJ_STORE_COMPUTE_EXECUTABLE`         | Supervised model management and private inference helper                                                                                  |
| `JJ_STORE_COMPUTE_NATIVE_RUNTIME_DIR` | Pinned bundled native artifact directory; Prepare verifies it without downloading another runtime                                         |
| `JJ_STORE_COMPUTE_IDENTITY`           | Stable 32-byte hexadecimal machine secret supplied through headless process configuration; macOS otherwise uses the installation Keychain |

Provider variables belong in global/per-agent Advanced configuration as ordinary
values or external secret references. Resolution occurs at trusted launch;
workers retain their launch environment until explicitly restarted. The
controller supplies managed local/paired inference endpoints and private process
tokens. No raw credential belongs in an executable path, command argument,
repository file or browser persistence.

The agent supervisor exports its verified paired custom CLI as
`JJ_STORE_AGENT_JJ_EXECUTABLE` to harness processes. Agent setup environment
values cannot override this reserved variable. Prompt examples quote the
variable to support executable paths containing spaces and privacy-safe
transcript paths.
