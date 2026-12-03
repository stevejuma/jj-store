# Architecture

Remote operator administration is independent of repository publication. The
agent editor replaces only private `remote_agents` configuration; effective
definitions change on server restart. A separate server-settings editor exposes
bounded service limits, protection and replication configuration while omitting
workflow hosts and launch-owned infrastructure. Conditional saves retain the
full-file revision and make any required reload or restart explicit.
`manage-agents` and `manage-configuration` are independent and imply neither
identity administration nor repository access. Explicit repository Write
onboarding reuses native authorization, snapshots and durable receipts. The
selected connection owns browser drafts and recovery intents; inactive responses
cannot replace another connection's state.

jj-store has two repository providers behind shared application services. Native
repositories publish immutable objects through a manifest. Existing Git-backed
JJ folders keep their code authority and select application metadata through a
companion Git ref. The browser, desktop host and custom CLI expose the
capabilities of the selected provider.

```mermaid
flowchart TB
  Browser[Browser application] --> HTTP[HTTP API]
  Desktop[Desktop host] --> Browser
  Desktop --> Terminal[Repository-bound PTY sessions]
  CLI[Custom jj CLI] --> RPC[Owner-only native RPC]
  CLI --> Local[Local companion provider]
  HTTP --> Service[Authorized application services]
  RPC --> Service
  Service --> Native[Native provider]
  Service --> Local
  Native --> WAL[Publication and receipts]
  WAL --> Objects[Immutable objects and manifest]
  Local --> Git[Git objects and owned companion ref]
  Service --> Search[Rebuildable search adapter]
  Capture[Private capture spool] --> Service
```

## Ownership boundaries

The model crates own identities, canonical records and pure domain rules. They
do not open browser sessions or run agent tools. `jj-store-object` owns bounded
object-store operations. `jj-store-wal` owns dependency inventories, selected
state, durable receipts and publication. Only the provider can select a new
repository state.

`jj-store-core` owns the five injectable collaboration-store interfaces, named
factories and shared projection/record engines. `jj-store-git` implements the
companion provider; `jj-store-native` adapts the native WAL coordinator. Hosts
select Agent, Work, Review, Thread and Reaction implementations independently
and supply authorization, actor identity and clocks. Cross-domain publication
requires compatible participants in one provider-owned publication group.

`jj-store-jj` adapts the pinned upstream JJ types and qualified code evidence.
Its focused `companion` feature can be consumed alongside stock `jj-lib` without
native storage or application services. Upstream JJ imports stay there and in
`jj-store-cli`; services consume owned interfaces. `jj-store-service` composes
the providers, authorizes reads and applies typed commands. HTTP and RPC retain
the same semantic policy. The source SDK guide is `docs/injectable-stores.md`;
its independent Cargo example demonstrates embedding and one-store substitution.

The Svelte application owns navigation, selections, drafts and request
lifetimes. It does not infer commitment from a successful upload. Committed
responses and refresh events lead to a new selected snapshot. Historical
selections remain pinned until the user changes them.

The read service separates interactive requests from explicitly bounded index
preparation. Verified immutable generations retain the exact operation and
current authorization checks. One preparation worker preserves interactive
capacity; shared disk reservations and resident-index estimates are disposable
resource controls. They do not replace manifest or source-operation authority.
See [reads and refresh](reads.md) for the supported endpoints and remaining
large-repository qualification limits.

Private physical observations join an exact current JJ checkout/sparse/policy
witness to a two-pass bounded file scan. The service verifies identical
metadata, policy and heads before and after the scan and current authorization
before returning. Observation admission survives caller cancellation until the
blocking scan exits. These private reads do not snapshot files, grant staging,
or provide command/checkout authority; transport and named-combination
qualification remain separate steps.

The same registered guard optionally captures a complete original physical
inventory for checkout recovery. It retains sorted file fingerprints and full
directory stamps, reproduces the existing physical digest, and shares scanner
admission through capture and final authorization. Its bounded canonical data
contains neither file contents nor write authority. Durable command linkage and
provider-owned per-path progress must qualify any later installation guard;
ordinary physical validation continues to reject changed editor state.

## What is authoritative?

Managed ACP presentation joins installation-owned captured identities to
repository AgentStore sessions through the capture normalizer's exact committed
aliases. Ready workspace names and operations come from retained workspace
proofs. Status reauthorizes the repository and recomputes these read-only
values, including after restart; saved projections do not become authority. The
browser does not derive native IDs or infer associations from names. This leaves
native AgentStore bytes, publication and ordinary discussion targets unchanged.

| State                         | Authority                                       | Rebuildable or device-local data        |
| ----------------------------- | ----------------------------------------------- | --------------------------------------- |
| Native code and collaboration | Manifest-selected immutable closure             | Search indexes and disposable Git cache |
| Local code                    | Existing JJ operation and Git-backed repository | Browser file listings                   |
| Local application metadata    | Owned companion Git ref                         | Device folder registry                  |
| Device installation           | Private installation identity and configuration | Window layout and session notifications |

The desktop host owns process lifetime and a private installation. It uses the
same HTTP application and bundled documentation as the browser. Its local
terminal bridge owns repository-bound shells separately from repository APIs;
terminal commands are not server mutations. See
[process lifecycle](lifecycle.md).

A metadata home may link to code in another repository. That link does not grant
access, copy code or combine their transactions. See
[projects](../concepts/projects.md).

## Application freshness

One authorization-session QueryClient and transport registry share independent
read leases. Exact immutable snapshots remain cached; events invalidate live
aliases and affected domain families. A single application SSE feed observes
committed native metadata, local heads and companion references, plus accepted
state-owner settlements. Refcounted monitors coalesce filesystem hints and use
bounded metadata checks to cover missed notifications. They do not walk history
or poll storage statistics. Witnesses are hints; every reopened read retains
current authorization and its original pin. Terminal output uses its own stream.

Canceling a read releases that caller's lease before an identical retry starts.
Other active callers retain their shared transport. Targeted reaction
invalidation uses the request arguments independently of snapshot-epoch keys.

## Stacks contract foundation

The service owns versioned local stacks intent, exact file/hunk selection,
preparation and receipt records. These distinguish code publication, device
selection and physical checkout completion. They currently define validated
contracts, with no executable stack commands or HTTP mutation capability.
Recoverable checkout and named-combination execution remain qualification work;
opening a view does not create or snapshot a combination.

Owned recovery records separate stable physical/profile scope from current code,
binding and combination generations. Exact status binds the original request ID
and intent digest. Public results validate the preview and historical receipt
together and exclude installation paths, principal, private execution archives
and retention references. Pending discovery is actor scoped, excludes terminal
outcomes and admits at most 128 records within an eight-MiB response. The server
journal projects these records from existing private state; runtime admission,
HTTP routes and durable cancellation coordination remain separate work.

Current workspace-discovery contracts retain exact repository/registration/
operation input and a complete observed selection separately from those
historical outcomes. Readiness distinguishes absent configuration, ready, stale
selected code and pending recovery. The bounded public catalog includes selected
named combinations, their targets and code, and applied-stack membership. It
excludes proposed after-state and private retention. Catalog projection alone
cannot determine current readiness: the registered runtime must join current
observation and original journal recovery before transport or controller use.
Unreadable state cannot be presented as an empty workspace.

A private physical scanner supplies bounded, revalidated observations for future
checkout preparation. It fingerprints exact bytes, modes, paths and workspace
identity, including ignored and untracked obstacles. It reads symlink targets
without following them and returns no partial observation for unsafe entries,
limits, cancellation or disagreement between its two passes. Current limits are
8,192 cumulative entries, 16 MiB cumulative content across both passes, 2 MiB
per file, 64 directory levels and two seconds. This inventory is not a JJ
snapshot, displayed Unstaged assignment or filesystem CAS.

The private provider baseline selects the named workspace's working-copy commit
at an authorized operation/view. It reads exact raw file/link digests and modes,
bounded to 4,096 file entries, 8 MiB total and 2 MiB per file. The private
service comparison retains tracked ignored changes and every untracked file/link
as a checkout obstacle. JJ's matcher applies explicitly captured global/exclude
and per-directory rules; nested rules do not reinclude an ignored parent
directory. The scan captures regular `.gitignore` bytes within its two-pass
observation. No scan endpoint or active Unstaged assignment is supplied by these
helpers. Current checkout/sparse proof, global/exclude capture, foreground
coordination and fresh apply/checkout checks remain required before commands
become available.

The operation-pinned stack read owner projects real parents and graph
annotations without loading file details with history. Net file summaries and
selected patches compare explicit tree boundaries. It retains unloaded and
unavailable content plus file modes and ordered rename/conflict source terms.
Caller cancellation and view disposal release their own reads. Presentation hunk
IDs grant no execution authority.

The stack controller accepts optional lazy source-file and patch adapters. Each
inline file list and adjacent diff owns its loading, retry and continuation
state. Read-scope changes cancel stale reads and preserve other open diff
origins. Unstaged uses the same authoritative source reads; unavailable text
patches remain explicit. Command controls check individual provider
capabilities, while browsing and Copy remain available without an executor. The
production App explicitly injects a repository-scoped Stacks owner for
LocalTrusted registered Git-backed JJ folders with a matching binding generation
and code-read capability. Bookmark pickers and histories load bounded pages;
conflicted/deleted targets retain an unavailable reason. Stacks route
restoration does not load the ordinary Log graph, and graph preparation uses the
existing application notice and explicit action. Failed refresh retains the
previous complete read owner; valid loaded history and adjacent diffs are
revalidated without retaining obsolete cursors. Teardown cancels discovery and
Stacks-owned reads without closing the shared transport. Controller,
production-bootstrap Storybook and cold real-folder tests cover this boundary.
Physical scans and the recoverable command executor remain separate
implementation work.

A checkout without explicit setup retains an absent target and combination. The
Settings-style target picker selects only an exact advertised bookmark/head in
the current read scope. Refresh and disposal reject late choices. Choosing a
read target enables branch browsing but leaves Workspace empty and does not
initialize, snapshot or publish code. Missing combinations cannot imply applied
membership or expose an Unstaged file list.

The complete registered physical inventory also supplies a private
unchanged-tree checkout guard. It shares scan admission, checks binding/current
authorization, and retains admission through actual cancellation exit. No scan
snapshots code or grants command authority. Pinned native read snapshots retain
their existing membership, epoch and deadline rules; their private allocation
does not change public DTOs or publication boundaries.

The private physical guard also supplies a complete fresh inventory to the JJ
provider's interrupted file installer. It shares registered access, scanner
admission, cancellation and deadlines with ordinary validation. The provider
alone interprets exact saved progress; fresh data neither normalizes editor
changes nor grants a transport write capability.

## Interactive agents

The service defines typed installation-local execution and workspace interfaces;
the server composes its optional supervisor with a configured ACP executable
over inherited stdio. ACP implementation is not imported by service, model or
WAL. Code-repository access is checked independently of project/task homes. See
[agent sessions](../guides/agent-execution.md).

Installation agent setups are separate from repository AgentStore evidence.
Session views retain the original setup ID and project a live connection only
from the supervised process and completed ACP handshake. Legacy journals default
the association to unassigned and descriptions to empty. Optional last activity
time belongs to the private execution journal and advances only when an event is
retained; it neither establishes live presence nor changes repository authority.

Execution-event observation times are optional private journal metadata. New
captures preserve the same value through AgentStore's existing observation-time
field without changing source-sequence identities, native object formats or
manifest authority.

The application separately owns a fixed runtime catalog and explicit tooling
installer. Its private versioned directories and selected receipt live outside
repository checkouts; neither Lapis ACP nor repository services install tooling.
Discovery and process launch share that selection. Installation never changes
AgentStore, starts a session or supplies credentials.

## Warm workers and conversations

The installation supervisor owns saved agents, warm process generations and a
durable conversation journal. Explicit control version 3 initializes one adapter
independently of its bounded session scopes. A conversation owns a canonical
AgentStore transcript at a metadata home, with typed links from originating
discussions. Every participant, attachment, origin link and sanitized prompt
frame is prepared before prompting. Unknown outcomes remain retained and are
never replayed automatically. Four workers, one active turn per worker and
bounded queues constrain resource use.

Agent model discovery is a LocalTrusted Admin read separate from repository and
conversation execution. It negotiates advertised configuration in a private
installation directory with no prompt, code binding or application chat.
Discovery shares the four-process limit, rejects permission/activity traffic,
closes and reaps its child before completing, and stores sanitized choices in
memory only. Foreground shutdown waits for active discovery cleanup as well as
live workers.

## Local inference ownership

Agent feedback resolves the exact committed message, tool invocation or tool
output through the selected AgentStore snapshot before reading or writing its
ThreadStore discussion. Native and registered local providers retain their own
authorization and publication paths. Tool reactions do not enter prompt context;
committed discussion replies become eligible only on an explicit Send. Rich tool
views display retained evidence and never read current working files.

The installation supervises the separate compute helper and maintained local ACP
agent. MeshLLM owns native inference, while the app owns model receipts,
resource limits and explicit paired-machine admission. The coding helper runs on
the requesting machine under ACP permission decisions. These runtime
dependencies do not enter storage, WAL or repository publication authority.
Installation settings and credential references remain outside repository
checkouts. Exact context snapshots publish through the existing sanitized
AgentStore messages and receipts.

Agent prompt preparation retains typed committed reply records and a sanitized
Markdown context document. Section/reply reservations acknowledge only an exact
started request; native and local mutation/receipt authority remains unchanged.

Conversation presentation uses shared source adapters and session-owned draft
state. Ordered assistant segments preserve observed tool boundaries; old
captures without order evidence do not acquire invented offsets. ThreadStore
owns comment submissions and validated answer links. The browser can display
protocol blocks, but only publication-selected links mark comments answered.
Recorded detail reads expose the same bounded, authorized feedback as live
participation.

Workspace inspection is a separate session-bound read of the verified code
binding. The server resolves the owned checkout, applies repository access and
bounded readers, and emits scoped freshness events. The browser retains clean
observations in session memory without making them repository authority. File
comments remain ReviewStore-owned and conversation batches reference exact
repository-qualified revisions; native and local publication stay independent.

Conversation discovery uses a dedicated tool-free helper outside ACP and coding
workspaces. The server freezes authorized visible capture and model settings
before inference; ThreadStore selects canonical metadata through existing native
or companion publication. AgentStore keeps the raw captures. Search enriches
existing Thread hits and directory rows rather than publishing another
authority.

The macOS ChatGPT plan provider keeps OAuth, signed identity validation,
Keychain custody and serialized refresh in the application supervisor. A worker
receives only access tokens over an owner-only Unix socket with an account-bound
capability and process-generation lifetime. The bundled agent uses the fixed
public Responses endpoint and consumes SSE internally. Exact output replay and
opaque reasoning live in bounded worker memory; AgentStore capture remains
sanitized. Account settings and tool-free metadata selection are independent.
This path has no Codex CLI authentication dependency.

The installation Directory service is independent of repository access policy.
Its server-owned implementation selects content-addressed profiles, token
bindings, media and custom emoji through an installation object manifest. HTTP
and CLI callers share typed admission and durable receipts. Repository providers
consume portable emoji snapshots as validated data; the directory is never
repository publication or agent authority.

## Directory image preparation

Installation avatar and custom emoji uploads share a binary request with a
stable request identity. The service checks the personal actor before consuming
source bytes, normalizes large raster photos on a bounded blocking worker, and
publishes only bounded assets, previews and a receipt through installation
manifest CAS. Source files are not retained. Retrying the original source
recovers its selected receipt; saving the profile or emoji remains a separate
conditional command.

Workflow host configuration is operator-owned data. LocalTrusted Admin can save
admission and an optional local host through the existing settings API. Shared
HTTP/native-RPC admission reloads at a fenced publication boundary. The CLI owns
the optional execution loop; service and storage remain independent of it.
Changing idle settings preserves listeners, journals and native formats.

Managed runner environment settings are separate from repository wiring. The CLI
resolves verified installation-native workspace links, derives identity from the
selected local service and uses recorded job source pins. Each workflow home
retains an independent journal. This adapter reuses existing registry and
workspace managers; core server publication gains no workflow executor.

The CLI-owned GitHub workflow executor reads YAML and source from the same
recorded native revision, then verifies supported YAML filters against the
original event. The external Forgejo Runner local `exec` interface owns job,
matrix and dependency execution in Docker. WorkflowStore retains scoped reports
and logs through existing receipts; the browser discovers steps independently of
log pagination and loads pinned output on expansion. A non-match is skipped, and
retries retain original source pins. This profile needs no Forgejo server;
remote runner registration/polling and ConnectRPC remain separate work.

The isolated `jj-store-read-index` crate owns disposable redb generations and
secondary query structures. The service supplies admitted immutable facts and
retains authorization and native hydration. Storage, model and WAL do not depend
on this engine. Native host sessions share the bounded source/projection owner;
conversion to another storage source resets it.

## Shared application and catalog presentation

The browser and application-classified Storybook stories mount the same
production application root. Hosts own transport creation and disposal; catalog
adapters provide deterministic local controllers. Component and prototype
stories identify their narrower scope. A repository spec-validator check rejects
alternate application shells. Fixture controls sit in labelled padded panels
with dotted borders and are excluded from product captures. The repository's
`docs/validation.md` describes Docker and native development checks.

In compact browser layouts, the relocated application toolbar stays inside the
labelled Application navigation landmark, including Settings. This retains
assistive-technology navigation while the same controls move between placements.

File refresh keeps immutable identities attached to visible rows until their
replacement is ready. Selecting a file pins its known commit even while
reference restoration is pending, so an interrupted refresh can still open the
source.
