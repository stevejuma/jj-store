# Configuration

The server consumes strict **format 2 TOML**. `jj-store init --local` generates
a LocalTrusted installation; `jj-store init --hosted` generates an authenticated
reverse-proxy installation. Both create private identity and embedded RustFS
state. Prefer their output to manually constructing installation state.

```sh
jj-store config check --config /absolute/private/server.toml
jj-store run --config /absolute/private/server.toml
```

`config check` parses and validates without contacting storage. Startup checks
runtime ownership, storage and credentials separately. Unknown keys and older
formats are rejected. Relative paths resolve against the configuration file, not
the shell's current directory. Secret values are never accepted in TOML; use the
supported environment or OS-credential references.

The published container defaults to `jj-store serve-hosted`. On an empty
`/data/jj-store` it reads `JJ_STORE_PUBLIC_URL` and `JJ_STORE_OPERATOR_TOKEN`,
writes only the operator verifier, and creates the same hosted configuration.
Later starts reuse the persistent volume and no longer need the plaintext token
for startup.

## Configuration locations in the app

Profile-menu **Settings → Local service** owns installation resource limits,
Protection, authority storage and backup inventory. Repository settings opens
from the repository page's gear: **Search** edits that repository's search
configuration, and **Sync → Configuration** edits its upstream and worker
limits. These locations retain the same installation-owned configuration file,
save permissions and explicit activation requirements. Moving a control does not
move its persisted data or introduce a new configuration format.

**Add server** above Help saves a device-local connection outside repositories.
Selecting a server scopes its repositories, projects, agents and directory to
that installation. Appearance remains device-owned. Public selection and
destinations resume after restart. A direct same-origin authenticated server
restores its encrypted first-party browser session; proxied connections retain
their separate memory-only bearer session and require sign-in again. Unknown
connections require explicit recovery.

The gateway's activity WebSocket uses the registered remote origin and retained
installation identity. It never forwards the local browser's Origin or local
authority. Keep the remote `public_url` consistent with its registered address;
normal Host/Origin, token and repository admission still apply. Replacing the
installation at an address invalidates the old connection session.

Authenticated servers can opt into operator-owned `[remote_agents]` definitions,
paired executable paths and per-agent principal allowlists. Repository Write
grants remain independent. Remote callers select existing native WorkStore homes
and native attachments; runtime configuration stays operator-owned. See
[server configuration](../cli/jj-store.md#authenticated-remote-agents) for the
configuration shape. M27 retains separate installed-runtime, storage and
platform gates.

On an authenticated first-party browser, global **Server** settings presents
Overview, Limits, Launch, Protection and Storage. A `manage-configuration`
operator can conditionally save the server-safe limits, protection and
protection sections there; a repository's **Sync → Configuration** page saves
its matching replication entry under the same authority. Launch and Storage
inventory effective deployment values without making launch-owned paths or
storage migration remotely editable. Global **Agents** separately presents
Configuration and sharing plus Access onboarding according to the caller's
agent, identity and repository permissions. Workflow hosts, filesystem
selection, integrations and device compute remain LocalTrusted controls even
when their effective state contributes read-only inventory.

## Top-level fields

| Key                                  | Meaning                                                                                    |
| ------------------------------------ | ------------------------------------------------------------------------------------------ |
| `format`                             | Required format number, currently `2`                                                      |
| `bind`                               | Listener socket address; LocalTrusted requires literal loopback                            |
| `public_url`                         | Advertised browser/API origin; must match the admitted listener context                    |
| `insecure_loopback`                  | Explicitly permit plain HTTP for literal loopback                                          |
| `reverse_proxy`                      | Authenticated HTTP listener behind an external TLS terminator; defaults to false           |
| `custom_data_index_persistence`      | Persist disposable custom-data indexes; defaults to true and requires restart when changed |
| `state_dir`                          | Private installation state outside checkouts                                               |
| `operator_policy`                    | Private repository-creation policy path                                                    |
| `web_root`                           | Optional built application directory, including bundled `help` assets                      |
| `development_browser_annotations`    | Explicit local-only annotation policy; false for normal strict serving                     |
| `tls.certificate`, `tls.private_key` | TLS files for supported configured listeners                                               |

Custom-data indexes live under `state_dir/custom-data-index`. They accelerate
workflow history, task filters and application content search, with shared
native read projections for collaboration. Setting
`custom_data_index_persistence = false` keeps bounded in-memory readers and
disables disk persistence. Missing or damaged index files rebuild from the same
authorized source. Native repository formats and model capacity limits are
unchanged.

`reverse_proxy = true` is the only non-loopback plaintext server mode. It
requires authenticated access, `insecure_loopback = false`, no `[tls]` block and
an HTTPS `public_url`. The proxy must preserve the public `Host` and browser
`Origin`, pass WebSocket upgrades and keep the application port private.
jj-store ignores `Forwarded` and `X-Forwarded-*`; those headers never replace
the configured public authority. Coolify/Traefik can therefore own certificate
issuance and renewal while the image listens on ordinary HTTP. An exact HTTPS
`public_url` also enables first-party passkey registration and authentication;
the application listener itself does not need a certificate behind that proxy.

## Access and storage

`[access]` uses `mode = "local-trusted"` or `"authenticated"`. LocalTrusted
names installation/catalog files, `rpc_socket` and `permission`. Authenticated
access names installation/catalog files and uses repository-scoped credentials
at request time. Browser login exchanges one validated credential for an opaque
seven-day session under `state_dir/browser-sessions`; its key and encrypted
records are owner-only private installation state, not repository objects.
Registered passkeys use the same private directory. They retain a WebAuthn
public credential and an encrypted binding to the original token so live token
expiry, revocation and repository grants remain authoritative at login. Passkey
records are installation state and are not included in repository/R2 backups;
retain a recovery token when rebuilding an installation. Changing a mode is not
a supported implicit state migration.

`[storage]` uses `mode = "embedded-rustfs"`, `"filesystem"`, or the retained
`"external-s3"` schema. Managed RustFS names its runtime executable, persistent
volume, installation, credentials and ownership paths, loopback address, bucket
and region. The initializer creates the private state required by those paths.
Filesystem mode requires LocalTrusted Admin and rejects native search,
replication and backup entries. External S3 release qualification remains open.

Managed agent names, avatars and original setup associations remain private
installation state. Repository views may enrich recorded captures from their
exact admitted local associations. These read-only projections require no TOML
key or repository migration and remain distinct from portable AgentStore data.

The following complete filesystem configuration is parser-tested. Replace
`/DOCS_STATE` and `/DOCS_WEB` with actual initialized state and built asset
paths; the example does not create installation identity files.

<!-- config-example:filesystem -->

```toml
format = 2
bind = "127.0.0.1:7443"
public_url = "http://127.0.0.1:7443/"
insecure_loopback = true
state_dir = "/DOCS_STATE"
operator_policy = "/DOCS_STATE/operators.json"
web_root = "/DOCS_WEB"

[access]
mode = "local-trusted"
installation = "/DOCS_STATE/installation.json"
catalog = "/DOCS_STATE/repositories.json"
rpc_socket = "/DOCS_STATE/native.sock"
permission = "admin"

[storage]
mode = "filesystem"
```

The following authenticated reverse-proxy example is also parser-tested. It is
appropriate for a private container network where the proxy owns HTTPS and the
application owns embedded RustFS on loopback.

<!-- config-example:reverse-proxy -->

```toml
format = 2
bind = "0.0.0.0:8080"
public_url = "https://jj.ju.ma/"
insecure_loopback = false
reverse_proxy = true
state_dir = "/DOCS_STATE"
operator_policy = "/DOCS_STATE/operators.json"
web_root = "/DOCS_WEB"

[access]
mode = "authenticated"
installation = "/DOCS_STATE/installation.json"
catalog = "/DOCS_STATE/repositories.json"

[storage]
mode = "embedded-rustfs"
runtime_executable = "/usr/local/bin/jj-store-rustfs"
volume = "/DOCS_STATE/rustfs/data"
installation = "/DOCS_STATE/rustfs/installation.json"
credentials = "/DOCS_STATE/rustfs/credentials.json"
ownership = "/DOCS_STATE/rustfs/ownership.json"
address = "127.0.0.1:9000"
bucket = "jj-store"
region = "us-east-1"
```

## Request limits and protection

`[limits]` bounds concurrent requests, request seconds, native blob bytes and
inventory nodes. Defaults are [generated from Rust](defaults.md). These are
admission limits, not promises that every operation can finish on every dataset.
`[protection]` contains protected bookmark names and commit IDs. Semantic policy
is shared by RPC and application mutations; changing transport does not bypass
protection.

## Search

Each `[[search]]` entry names a unique repository, optional `enabled`, source
configuration and worker budgets. At most eight entries are admitted. Defaults
are 1,000 ms polling, 60-second timeout, 536,870,912 index bytes and a remote
snapshot every 32 committed source positions. A snapshot interval of zero
disables those optional snapshots.

Authenticated search requires a unique `token_environment` whose name begins
`JJ_STORE_SEARCH_TOKEN_`. LocalTrusted search derives its admitted principal and
must omit that credential field. Keep this difference when adapting an example
between access modes.

`source.scopes` maps labels to bookmark/workspace selections. Source settings
include `index_source`, include/exclude prefixes, maximum text bytes, files,
work and output bytes. Changing source identity rebuilds derived state. Index
paths live under installation search/adapter directories, not in checkouts.
Search faults degrade indexing independently of authoritative serving.

## Replication

Each `[[replication]]` entry binds one local repository to one upstream, a
`JJ_STORE_REPLICATION_TOKEN_...` environment reference and optional CA path.
Entries are unique by repository and limited to eight. The token needs the
appropriate upstream repository access. HTTPS is required except explicitly
admitted literal loopback HTTP.

`[replication.limits]` on the current entry bounds origins, closure entries,
objects, bytes, object size, polling, retries, circuit behavior and control
waits. See the [generated defaults](defaults.md) and
[sync guide](../guides/sync.md). Workers resolve credentials into memory; status
never returns them.

## Agent capture

`[agent_capture]` defaults to disabled. Resource limits cover readers, rescan
seconds, sources and pending bytes. Each harness entry names an exact profile
and product version. Transcript profiles accept optional approved roots;
OpenCode read-only API capture instead requires an explicit `endpoint` and no
roots. Its HTTP(S) URL must use a literal loopback address, root path, and no
credentials, query or fragment. Supported configured profiles are:

| Profile                        | Product version      | Source                                                                 |
| ------------------------------ | -------------------- | ---------------------------------------------------------------------- |
| `codex-cli-jsonl-v1`           | `0.156.1`            | Codex session JSONL                                                    |
| `codex-desktop-jsonl-v1`       | `0.159.2`            | Separate Desktop profile; installed-product qualification remains open |
| `cursor-desktop-transcript-v1` | `3.22.7`             | Cursor Desktop transcripts and explicit binding hooks                  |
| `cursor-cli-transcript-v1`     | `2026.09.26-dd393fe` | Cursor CLI transcripts and explicit binding hooks                      |
| `opencode-read-only-api-v1`    | `1.18.30`            | Explicit local read-only API                                           |

See [capture](../guides/capture.md) for setup and resolved root conventions.
Enabled automatic capture requires writable LocalTrusted native serving;
filesystem-only mode is not an alternative automatic native worker. The retained
OpenCode export profile is not enabled by the configured automatic reader UI.

Use **Reload saved settings** to activate capture configuration. The existing
worker drains before replacement; generation, pause policy, spools and original
import receipts remain retained. Runtime Resume does not override a disabled
saved/effective configuration.

## Saved settings and unsupported operations

UI settings may expose saved and effective values separately. Follow the field's
Apply/reload indication. Read-only inventory does not enable storage relocation,
access-mode transitions or launch reconfiguration. `[[backup]]` entries are
server-owned verified-copy workers: they do not change primary storage and they
do not make online restore or backup deletion available through the browser. Use
the [capability reference](capabilities.md) before configuring a deployment
profile.

Each `wal-copy` target names an HTTPS S3 endpoint, bucket, region, interval and
environment credential references. The worker runs once immediately, then at the
configured interval, and copies every installation-registered repository
serially into immutable namespaces. Live target status is exposed through
bootstrap without endpoint, bucket, object-key or credential material.

The hosted container may instead receive the fixed `JJ_STORE_BACKUP_*` family.
That creates one in-memory target named `r2` and does not modify `server.toml`.
A partial family or an interval outside 1–604800 seconds fails before listening.
Stop the server and run
`jj-store backup restore --config PATH --target NAME --repo-id ID` for offline
recovery into embedded RustFS. The installation lock excludes the running
server; the command verifies the selected immutable point, restores its manifest
last and performs full native recovery before success.

The private retained Stacks reword executor now joins journal, publication and
unchanged-tree pointer proofs. Witness-bearing request catalogs use version 3,
retain exact recovery inputs and reserve bounded receipt/checkout growth.
Earlier catalogs remain readable and are not upgraded by status reads. This is
an internal installed-policy boundary; no new configuration option, command
route, general checkout or writable UI capability is exposed.

Retained Prepared first apply resolves the existing authorized device binding
before restoring exact source dependencies. Source-backed current policy runs
after restoration and still rejects changed combination/code selection or
physical edits before publication. Revoked bindings cannot restore source state;
historical terminal retry does not repair it. No setup or configuration is
inferred from recovery input.

Current immutable policy is rechecked for unpublished original Prepared/Unknown
reword requests. Already-selected original publication uses acknowledgement-only
recovery after policy changes; it cannot reannounce a vanished candidate. These
private checks add no configuration or production mutation capability.

A known Published receipt cannot reauthorize candidate publication before its
checkout witness is saved. Lost selection retains the original receipt pending
and requires explicit recovery of the original selection.

Agent runtime selection is installation-owned private journal state, outside
repositories and TOML configuration. Settings explicitly installs fixed Codex
tooling into a fresh private directory. Failed verification keeps the previous
selection; interrupted unselected staging is never replayed. Discovery/launch
resolve that bin directory first, followed by device PATH and conventional tool
directories. There is no npm-cache search or global binary replacement.

The local macOS JJ Agent can use the `chatgpt-plan` provider with an opaque
`options.account` registration reference. Application defaults and per-agent
selections use the existing conditional settings writes. Accounts are connected
in Settings → Agents → Defaults; tokens are kept in Keychain. This provider has
a fixed endpoint and does not accept API-key or endpoint overrides. Model and
effort defaults apply only to the same provider/account. Configure conversation
metadata independently, and explicitly restart after saved launch configuration
changes.

Object-backed servers advertise installation profiles and custom emoji without a
new TOML section. The configured object store and installation identity
determine the directory namespace. Startup verifies reachable selected
records/media closure. A temporary store outage preserves server startup while
personal settings remain unavailable; corrupt selected records fail closed.
Reads do not create default profile objects. `operator_policy` continues to name
a private local policy file and controls create-repository or manage-identities
capabilities. Profile details and token identity bindings live in the object
store. Filesystem-only servers advertise this capability as unavailable.

Authenticated native deployments also support `manage-agents` for the **Agents →
Manage server access** editor. It saves only existing `remote_agents`
configuration with a full-file revision check and shows saved and effective
values separately. Tools and provider credentials remain on the server; Save
does not activate changes. **Reload saved settings** activates definitions and
allowlists without restarting the server or installing tools. Identity
enrollment and repository Write grants require their separate permissions.

## Reload saved configuration

Use **Reload saved settings** in the top-right **Application menu** (the
vertical kebab). It applies only supported saved domains on the selected server
and preserves unsaved drafts. Local administrators can reload service limits,
protection, sync, search, capture and available agent/Compute settings. On
authenticated servers, an enrolled `manage-configuration` operator may reload
service, protection, sync, search and server agents; `manage-agents` permits
server agents only. Neither permission grants repository access or execution
authority.

The dialog reports Applied, Current, Deferred or Failed for each domain. Active
agent launch changes and Compute relay changes wait for their next worker or
helper start; use the existing worker controls when appropriate. Reload does not
restart the server, disconnect listeners, install tools or replay prompts.
Protection and sharing changes fence in-flight publication and apply to retained
authority owners. If acknowledgement is lost, **Check original outcome**
observes the same request. Do not submit a new intent while that outcome is
unknown.

Listener/TLS, identity/access, authority storage, executables and web bundle
paths remain startup-managed. Backup execution and storage migration are
separate workflows. The existing `restart_required` API field remains compatible
and indicates a saved/loaded mismatch for reloadable domains.

The top-level `workflow_hosts` principal list defaults empty and activates
through explicit workflows reload. Optional `jj-store workflow-host` uses
private operator JSON outside checkouts; executor programs and secret references
are not repository configuration. See the
[workflow guide](../cli/jj-workflow.md).

Workflow admission defaults empty. Settings → Local service → Workflows writes
`workflow_hosts` and optional `workflow_host` as one conditional section.
`workflow_host` contains `enabled` and the flat version-1 `configuration` used
by the standalone host. Reload domain `workflows` activates saved admission and
idle local execution settings without changing listeners or storage. An active
poll/job or uncertain journal defers replacement; reload again after settlement.
Only the CLI composition provides managed local execution. Secret mappings
contain environment references; deployment credential values remain private.

Managed `workflow_host.configuration` also accepts version-2 environment
settings (`version = 2`, `host`, labels, command presets and agents), without
per-repository paths or a chosen principal. Verified installation workspace
links resolve job source IDs and exact revisions. Private host recovery, the
paired JJ executable, 1000-ms polling and local service owner identities provide
defaults; Advanced overrides are optional. Host admission remains explicit.
Legacy version-1 settings and journals remain supported.

## Settings image bounds

Settings image preparation accepts supported raster sources up to 20 MiB, checks
decode bounds and normalizes oversized images to the shared 512-pixel asset
boundary. Native hosts and HTTP handlers share this preparation; stored asset
and preview validation remains unchanged. These are fixed safety bounds, not new
runtime configuration fields.
