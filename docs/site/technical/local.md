# Local companion metadata

An explicitly registered Git-backed JJ folder can host application collaboration
without converting its code into native object storage. Its existing JJ
operation log and Git backend remain the code authority. An owned companion ref
selects immutable application metadata.

`jj-store-git` exposes this companion provider through independently named
AgentStore, WorkStore, ReviewStore, ThreadStore and ReactionStore factories.
Plain Git embedding needs no JJ or native storage dependency. The focused
`jj-store-jj` companion feature supplies qualified JJ source evidence when
needed. Application defaults retain LocalTrusted folder admission and filesystem
actor provenance. Loading and reading never initialize repository identity or
publish metadata; factory configuration remains host-owned.

For native hosts, `jj-store-jj::local_repository::inspect_workspace` resolves
the existing workspace, canonical repository/Git paths and optional companion
identity. It shares the CLI's existing default-settings discovery, including
bounded repository links and symlink rejection. `WorkspaceInfo::open_metadata`
rechecks the observed paths and carrier identity before opening the existing
store. `default_metadata_store` opens a separately admitted metadata directory
without exposing upstream settings types. Neither API loads or snapshots a
working copy, reconciles heads, initializes identity or reads repository-owned
executable settings. The host must still bind physical sources and current
window/vault authority; observed paths are data, not an authorization
capability.

Native and local code readers share storage-independent read limits,
diagnostics, cancellation and non-queuing worker admission internally. Existing
public query paths and default budgets remain unchanged. For an embedded history
reader, select `jj-store-jj` with `default-features = false` and
`features = ["local-history"]`. This includes the companion adapters and the
existing `local_browser` history, content and diff API, without native object
storage, WAL, application services or execution runtimes. The default `native`
profile retains all existing readers and mutations; `companion` alone remains
the smaller metadata-only profile.

Native historical revsets can combine separately prepared operation scopes while
retaining each selection's exact visibility. Reading or preparing those scopes
does not reconcile or publish repository heads.

The embedding host implements `local_browser::Access`, rechecking physical
source identity and current authorization, and supplies a registration
generation. Create a bounded `local_browser::Executor`, select an explicit
operation from `heads`, and reserve a private `query::cache::managed::Namespace`
with a matching local repository/generation binding.
`prepare_managed_code_index` builds the private standard JJ index; retain its
handle for `read_code_index` requests. Cancellation releases owned work after
worker exit. An external writer may advance the repository while old handles
retain their original operation; a changed registration generation or withdrawn
authorization rejects the read. Readers never snapshot dirty working files,
repair source indexes or reconcile heads. Working-tree inspection and checkout
remain native-only. The crate README provides an entry-point overview.

## Embedding in Tauri

Automatic saved-file history is separately owned by `jj-vault`. Its injected
`Repository` and native `Binding` retain checkpoints outside disposable indexes.
Hosts supply current vault admission, watching and progress, and drain editor
writes before `try_close`. Failed final capture keeps the same coordinator for
explicit retry. Guarded file/whole-vault restore retains a safety checkpoint and
original request receipt; it requires host writer protection. Remote transfer
and credentials remain host-owned. The backup transport exposes separate
`RemoteTransfer::connect` (HTTPS token), `connect_anonymous` (HTTPS) and
`connect_ssh` (host agent or default identity) entry points.
Credential/transport mismatches fail before storage initialization. SSH is
noninteractive and keeps strict host-key verification; no private-key upload or
generation is provided. These embedding primitives do not enable
original-repository writes or qualify an application's SSH/provider flow.
Ordinary immutable history reads never capture files or infer restore authority.
They remain available when publication briefly exposes one operation alongside
its ancestors; a divergent operation frontier stays unavailable and is never
merged by a read.

`jj-history-service` owns the transport-independent read service using the
focused local-history profile. Native hosts construct it directly with admitted
caller scope/origin, physical vault identity and generation. The retained
`Context.window` field is an opaque caller scope, not evidence of a WebView.
Private hosted IPC and HTTP authentication remain the application's
responsibility.

`tauri-plugin-jj-store` reexports those shared types and provides the optional
read-only Tauri bridge. Enable its `tauri` feature to register
`Builder::new(history).build()`. Default plugin permissions are empty. Grant
`jj-store:local-history` only to intended windows.

Implement `Admission::admit` using the host's actual caller window/URL, live
vault token and physical root. Return a fresh `local::Access` with current
identity and generation checks at every entry and completion. The host supplies
a private absolute cache directory and trusted `Config`; neither roots nor
generations are renderer inputs. Stored vault/handle strings grant no source
authority.

The transport accepts `heads`, `open`, `status`, `read`, `blame` and `close`,
with a strict inner request object carried as a JSON text `request`. Both
directions use the versioned envelope `{ "version": 1, "data": ... }`. Tauri
transports this text without parsing inner integers as JavaScript numbers. A
client must retain unsafe integer tokens without rounding; ordinary `JSON.parse`
is insufficient. Unknown envelope versions/fields fail closed. Encoded requests
are limited to 128 KiB and responses to 16 MiB, in addition to the underlying
read budgets. The crate's `schema` example exports the complete public
inner/envelope contract. Direct Rust `History` calls remain typed and do not use
this transport codec. `heads` takes `vault`; `open` adds an exact `operation`
from the admitted heads or retained selection and returns an opaque handle.
`status` takes `vault` and `handle`, reporting `preparing`, `ready` with the
exact snapshot, or a retained failure. `read` adds the existing local query
object. Close releases only the invoking window's exact vault/handle.

Ready handles support commit history/diffs, unfiltered operation graphs and
operation-parent deltas. Op Log requests use `graph: "operations"` and
`kind: "operation_diff"`; their existing DTOs retain full operation identities.
Historical detail must be in the original pin's ancestry and an explicit parent
must be a real edge. The reader uses bounded metadata proof without source-index
repair, source writes or generic advanced-query fallback. Root/multiple-parent
outcomes remain explicit; unknown or out-of-scope operations fail closed.

File revision history uses the existing log query with a literal fileset, for
example `all() & files(root-file:"Note.md")`, equivalent to JJ's positional file
filter. JJ owns ordering, merge, conflict and deletion semantics. Prepared reads
require complete upstream changed-path metadata under the original work, byte,
memory and time limits; missing coverage requests private derived preparation
instead of falling back to file bodies. The Tauri service extends that index in
bounded batches at the same handle and retries only this typed read condition.
Current admission, cancellation and generation remain checked throughout. Source
files, source indexes, heads and refs are preserved. Hosts should expose
progress for the whole read, including preparation, and retain the selected
operation. File-content and cross-operation predicates remain unqualified.

`blame` accepts the same vault/handle plus a query containing an exact commit,
literal path and optional continuation. It reuses the existing native annotation
algorithm and bounded progress cache; cursor scope is native-owned by the
retained handle. Every page rechecks window/vault authorization and generation,
and stays on the blocking worker through completion. Display the returned
attribution with recorded text from `file_at`, using its native file ID as the
membership proof. Neither annotation nor text reads snapshot dirty editor bytes.

At most one preparation runs at a time; ordinary reads retain separate worker
capacity. The service bounds retained handles and window scopes. Close publishes
preparation cancellation before handle removal becomes observable, then waits
for actual owned work to exit. Native `revoke(window)` cancels and drains only
that window; `shutdown()` fences admission and drains all scopes, including
cleanup already in progress. Hosts must await these calls before releasing vault
authority. Destroyed-window/exit transport hooks provide final cleanup. Code and
companion state remain untouched; conversion, mutation and metadata publication
have no command here. Service fixtures and compilation do not establish Notes or
native WebView product acceptance.

### Typed renderer client

`@lapismd/jj-history` supplies generated types and bounded runtime frame checks
from the native schema. `HistoryClient` binds one opaque vault token to an
injected text transport; `tauriHistory` from its `/tauri` entry accepts the
application's public Tauri `invoke` function. Neither entry imports a native
runtime or chooses source, cache, window or vault policy.

Call `heads()`, select an explicit operation, and retain the handle returned by
`open(operation)`. The application drives `status(handle)` while preparation is
pending and calls `read(handle, query)` when ready. Call `close(handle)` when
finished and retain a failed close for explicit recovery. Transport failures
propagate; there are no implicit retries or polls. Vault teardown still requires
the native drain described above.

For attribution, call `blame(handle, { commit, path, continuation: null })` on a
ready handle. Display partial ranges while `complete` is false and pass its
opaque continuation to the next call. Keep the operation, commit and path fixed
through the sequence; no implicit polling or retry is supplied by the client.

Safe integer tokens decode as JavaScript numbers; full-width values decode as
`bigint`. Large inputs must be supplied as `bigint`; already rounded numbers are
rejected. The integer-only decoder rejects duplicate keys, fractions, exponent
tokens, invalid shapes and excess nesting while preserving arbitrary record key
spelling. Strings retain exact Unicode and escaping. The generated contract and
independent archive tests cover source drift, runtime imports and TypeScript
consumption. These checks do not qualify Notes application integration or a
published package.

```mermaid
flowchart TB
  Folder[Registered JJ folder] --> Code[Existing JJ code and operation history]
  Folder --> Ref[Owned companion Git ref]
  Ref --> Commit[Selected metadata commit]
  Commit --> Previous[Previous metadata commit]
  Commit --> Domains[Work, Agent, Review and Thread descriptors]
  Domains --> Blobs[Canonical records as retained Git blobs]
  Commit --> Evidence[Explicitly retained evidence closure]
```

## Recorded file annotation

Native and registered local repositories share the pinned JJ `FileAnnotator`
through their authorized core-index readers. Data-only annotation state and
verified summaries are retained, with eight idle-LRU slots and ten-minute
inactivity expiry under shared memory admission. Slow active work renews its
expiry. Each request visits topological windows of 64 commits in a cooperative
one-second slice, subject to ordinary read/work limits. Blobs are capped at 256
KiB, selected files at 32,768 lines, pending sources at 32 and parents per
visited commit at 16. These safeguards are application allowances, not JJ
configuration defaults.

Annotation runs on an admitted blocking worker. Synchronous JJ comparisons
cannot be preempted; cancellation stops later work and rejects late results,
while admission remains held until the comparison exits. This accepted latency
tradeoff does not permit source index repair, snapshotting, imports or writes.
Progress requests can exceed the cooperative target, and full Linux attribution
may be much slower than progress responses.

## Local stack workspaces

The Stacks page operates directly on a registered ordinary local JJ folder using
jj-lib 0.46.0. Setup retains the existing checkout and creates a megamerge from
the target plus distinct applied tips, with a WIP child retaining unfinished
edits. Membership or target changes rewrite that app-owned merge and let native
JJ descendant rebasing preserve the WIP delta and both change identities.
Switching snapshots the outgoing workspace and checks out the selected
workspace's WIP. Active refresh follows normal JJ ignore, auto-track,
sparse-checkout and file-size policy. Rewrites propagate through native
descendants; Refresh and Switch do not rebuild saved branch membership. Explicit
Reapply saved branches reconciles it when needed. The preview offers
conservative cleanup of legacy merge heads using recorded retention-reference
transitions across at most 256 linear operations. Referenced heads and user
descendants remain protected; matching a commit description alone never proves
ownership.

Operation-owned topology groups aliases and proven linear dependencies,
independent of loaded history pages. A 50,000-step total ancestry budget bounds
it. Traversal stops at merges, and a shared applied base of sibling heads keeps
its own action ownership. Incomplete topology is reported rather than guessed.
Grouped unapply validates all supplied members and publishes their removal in
one native transaction. Saved branch membership and TOML format remain intact.

Names, target branches, ordered membership and local retention bookmark names
are saved atomically in `.jj/jj-store/stacks.toml`. This file is outside tracked
repository contents. Code trees stay in JJ, retained by internal local bookmarks
excluded from application branch choices. Each physical JJ workspace has its own
configuration namespace.

Core production controls cover setup, create/switch, target selection,
apply/unapply, Settings and workspace deletion. Open **Workspace actions →
Settings** to edit the active workspace's name and target branch in the inline
sidebar. Saving previews both values together before applying them. A name-only
change preserves the merge and WIP; changing the target rebases unfinished work
with JJ's normal conflict handling.

**Delete workspace** requires confirmation and removes only the saved entry in
`stacks.toml`. The physical checkout, user branches, commits and unfinished work
remain in JJ; the internal retention bookmarks keep that work reachable.
Deleting the active workspace clears its selection. Select another named
workspace to resume it, or create one from the retained checkout.

Ordinary local controls also support selected whole-file and issued text-hunk
commit/transfer/split, inline commit editing, bookmark creation/rename/deletion,
reword and empty insertion, native move/reorder/rebase/squash/uncommit,
abandonment, selected WIP discard and bounded text-conflict resolution. Native
`squash_commits` and descendant rebasing preserve the merge/WIP change
identities without reconstructing the combination. Emptied WIP is retained.
Delete stack removes only its top bookmark; lower bookmarks and commits remain
reachable. Repository-wide Undo/Redo includes CLI operations and retains current
Git bookkeeping; it does not restore TOML. Ordered multi-sided text versions
support in-app review and complete-file resolution. The lazy conflict reader
bounds total version text to 256 KiB and term count to 1,000; native ordering
and absent terms are preserved. Partial binary/mode/type hunks and structural,
mode, binary or oversized conflicts retain explicit unsupported reasons in the
UI.

Preview is advisory; commands validate the shown operation and settings
revision. After a lost response, refresh current JJ state and inspect its
operation history before another attempt. A reported settings or checkout
failure after publication identifies the applied operation rather than inviting
a repeat. CLI selection of a different working change detaches the active local
selection while retaining named workspaces.

The retained executor described in historical sections below is superseded for
this local Stacks profile. Manifest-backed execution remains a separate
provider.

## Selection and retention

The companion ref lives outside ordinary branches, tags and upstream `refs/jj`.
Its commits retain predecessors through parent edges. Domain records and
evidence have real Git tree entries; object IDs in JSON alone are insufficient
to retain data through Git garbage collection. Readers audit the selected
inventory and closure. Staged blobs remain unavailable until the ref selects
their candidate.

Local commands use expected-old-value ref publication, stable request identities
and durable receipts. A race re-evaluates typed intent against the current
selection. A publication error may remain unknown until receipt lookup resolves
it. Updating one metadata domain preserves the others.

## Code and metadata are separate

A filesystem Save writes the selected working file. It does not snapshot code or
publish companion metadata. Likewise, creating a task does not commit the linked
code. Ordinary JJ code undo does not rewind collaboration. There is no atomic
transaction spanning the JJ operation log and companion ref.

Read-only commands do not initialize absent metadata or actor state. Local
project, task and supported collaboration CLI commands can run without the
native service. Browser access still requires the application server to admit
the device folder and supply authorized, pinned reads.

## Read-only code browsing

Metadata, bookmark/workspace windows and selected directory/file/comparison
reads use scoped operation-pinned access. They do not rebuild the source index,
import missing extra metadata or walk all Git history before dispatch. Detailed
commits, log and evolution use a separately prepared generation with
selected-view visibility and exact conflict-aware reference annotations. Its
read-only decoder and preparation outputs are owned by the application, outside
source repository authority. Query admission and current device registration
remain independent from preparation admission.

The local query contract also supports bounded stack history from an exact head.
A supplied base excludes its ancestors; omitting the base reads target history.
The response retains graph parents and annotations at the selected operation.
Continue with the opaque query-bound cursor. Comparing the boundary and head
trees gives the net changed paths, including removal of changes later reverted.
These are read APIs; they do not apply stacks, snapshot disk edits or change
checkout files.

Private working-tree helpers also read the named workspace's exact
operation-pinned baseline and compare raw file/link digests with bounded
physical observations. They retain ignored/untracked checkout obstacles and use
JJ's ignore matcher on captured bytes. These helpers add no browser/API route
and do not establish an active combination's Unstaged work. A current provider
also reads existing checkout metadata with explicit byte/entry bounds, proves
its selected operation and tree, and captures sparse scope plus actual global
and repository-exclude rules. The service observes these witnesses before and
after the physical scan and rejects metadata/policy changes or revoked access.
It never initializes missing state. Canceled scans retain admission until their
worker exits. The registered `working-tree/observe` transport takes an exact
operation and expected binding generation, resolves the folder on the server,
and returns bounded change summaries and read fingerprints. It excludes raw
contents and private policy bytes/paths. Active-combination assignment and
production UI integration remain separate steps before these physical reads
populate Unstaged.

Historical stack recovery has a separate provider identity read. It returns the
same digest of the canonical root path and root/`.jj` device/inode identities
used by current observation, checking it twice across authorization. Directory
opens refuse links; paths are limited to 4096 bytes and use the existing bounded
reader worker. This read does not load heads, operation/index stores,
checkout/tree-state, ignore policy or working files. Missing or damaged current
code therefore does not hide the stable physical identity, and reads perform no
repair. Replacing either directory changes the identity or fails the read;
replacement during the read and revoked access are rejected. The server must
still resolve the registered folder and validate original actor, scope, request
ID and intent before journal access. Runtime, transport and writable UI remain
unwired.

## Portability and limits

Stack preparation retention uses a separate reserved
`refs/lapis/stacks/prepared/v1` namespace. An immutable slot binds the exact
repository, physical workspace, principal, request, intent and preparation to
archived operation/view and code evidence. The retainer links actual code
commits, trees and blobs before selecting the ref, so the archive survives Git
GC and loss of source operation/index files. Exact retry verifies and syncs the
original loose or packed ref. A selection failure can remain unknown; an
existing conflicting or malformed slot is never overwritten.

Read lookup does not create a slot or companion state. These refs are outside
user branches and ordinary selected push and are retained without automatic
deletion. This is an archival primitive: it does not recreate source operation
ancestry, generate production commands, publish operation heads or coordinate
checkout. Writable Stacks capabilities remain unavailable until those execution
and recovery gates qualify.

Private foreground coordination now takes the same working-copy lock used by the
pinned stock JJ CLI. Acquisition is nonblocking: a held lock reports Busy. The
lease rechecks the exact authorized checkout, operation heads, ignore/sparse
inputs and directory/lock identity. Cancellation or process loss releases the
kernel lock without altering checkout files or bookkeeping. Unsafe or replaced
lock entries are rejected, and release never removes a replacement file.

This is a metadata coordination primitive. External editors do not use this
lock, so apply and checkout still need fresh physical-byte guards. No runtime
write capability, operation publication or checkout recovery is enabled by the
lease alone.

The private reword provider now writes real unpublished candidates at the
lease's exact operation. It checks visible parent ancestry, retains stable
change and author identity, completes descendant rewrites and reports exact
local bookmark terms. Source admission uses the bounded evidence archive; this
initial unsigned, resolved-tree profile permits at most 4096 source commit
records, 1024 local bookmarks and a 64-KiB message, with a 30-second preparation
deadline. It requires the named checkout tree to remain unchanged. Root, hidden
or unsupported inputs remain unavailable, and no client patch or physical
snapshot is involved.

The lease and worker remain owned until candidate work exits after cancellation.
Authorization loss withholds the candidate result. Source/prepared archives are
compatible with reserved-ref retention, but preparation does not select a ref,
journal record, head or checkout metadata. Server intent and policy composition,
operation-ancestry recovery, publication and checkout gates are still
unfinished; the application continues to advertise no Stacks write capability.

Recoverable preparations now have a complete bounded operation-ancestry archive,
including every historical view and its code/evolution dependencies. Capture
uses no-follow operation/view reads and the owned read-only Git decoder, so it
neither creates an index nor imports missing extras or no-GC refs. Admission
permits at most 4096 operations, 100,000 code records and 16 MiB of archive
data, with a 30-second deadline and support for stricter limits. Missing
ancestry or unsupported/malformed records fail without partial selection. Lost
original extra records also fail; recovery never substitutes a synthetic change
identity or imports replacement extras.

A version-2 record in the same reserved preparation namespace retains this
history alongside the unchanged selected capsule. Existing capsule-only
version-1 slots remain readable and cannot be upgraded or overwritten. Real
historical code has Git reachability even when it no longer belongs to the
selected view. Lookup and exact loose/packed-ref replay verify the whole archive
after source metadata loss and Git GC. Upstream operation/view writes and reads
in a private disposable cache prove exact reconstruction; source metadata is not
implicitly recreated. Server policy/journal composition, source restoration,
publication and guarded checkout remain unfinished.

Real reword preparation uses strict source-history capture before candidate work
and returns the full candidate archive with its effect report. It checks that
every original operation, view and code record remains unchanged. Missing
original extras now fail before any upstream import or candidate write. The
result can feed version-2 retention directly; source repair and runtime
execution are still separate gates.

Explicit source-history recovery can now restore missing immutable operation and
view records after source operation-store and derived-index loss. Before
execution, the foreground provider captures a version-1 private recovery witness
with a bounded canonical encoding, domain-separated digest, original checkout
and operation/view identities, current policy/heads and physical Git binding.
The server must retain it with the original authenticated request; it is not a
client-supplied recovery path or permission.

Recovery revalidates that witness and acquires the normal nonblocking JJ lock
before reading the matching reserved preparation. It checks all existing native
records for conflicts and unsafe links before creating any missing source
record. Synced create-only rename restores exact unpublished records, including
the original operation-store profile marker. Identical existing records retain
their bytes, and exact retry verifies and syncs them. The provider keeps its
worker and lock until canceled work exits; process-loss retry uses the saved
witness and same retention key.

This does not recreate a derived index or lost Git extras, publish a head,
change companion state, update checkout metadata or touch physical working
files. External editors still need separate physical-byte guards. Original
journal/policy composition, extra/index recovery, head publication and guarded
checkout remain required before enabling Stacks mutations.

A separate explicit recovery step can restore missing GitBackend extra metadata
from that same acknowledged archive. It holds the foreground lease and acquires
the upstream extra-table lock without waiting. Existing complete commit fields
must match the archive before any missing segment or head is selected. Private
upstream serialization checks canonical records; source writes are synced and
create-only. Existing bytes, native change IDs, predecessor history and conflict
terms remain intact. The bound is 4 MiB per segment, 16 MiB aggregate, 128
segments and 64 heads. A missing coordination lock may be created during
preflight; it does not select metadata.

Interrupted writes can leave exact immutable segments without head markers.
Saved-request retry verifies them and completes the remaining records. Tests
cover cancellation, process loss, replaced locks, authorization loss, unsafe
links, oversized files and conflicting original/orphan records. This explicit
repair never imports Git refs, synthesizes change identities, creates a derived
index, publishes an operation or writes physical checkout state. It does not
enable application mutations.

Explicit index restoration uses the same saved archive, independently of
extra-metadata repair. The existing bounded disk-backed builder supplies
separate indexes for the original and candidate operations. It never reads
source commits, imports missing extras or rebuilds source indexes through a
latest operation. Private framing/hash checks precede native decoding with
fallback operation/view traversal denied. Complete indexed change IDs and parent
edges are checked against the archive; the original operation cannot acquire
future candidate visibility. Valid existing CLI indexes retain their bytes even
when their segment layout differs from reconstruction.

Source writes create missing immutable segments before selecting their operation
associations. Cancellation or process loss after one association reuses the
original request and completes the other without replacement. Unsafe links,
unsupported or conflicting mappings, authorization loss and directory
replacement stop selection. The bound is 128 commit segments, 4096 associations,
4 MiB per segment, 16 MiB aggregate and 128 MiB private scratch under the
30-second worker deadline. This does not publish an operation head or write
companion/checkout state; application mutations remain unavailable.

An explicit retained-head publication step now uses the original request's saved
witness and acknowledged candidate. It keeps ordinary history restoration
strict, but separately proves current operation ancestry for publication. Source
operation/view, extra metadata and original/candidate indexes must be complete
before any head is selected; publication does not silently repair them. The
original foreground lease and actual upstream head-store lock stay held through
selection. Native decoding verifies operation identities without loading a
latest repository, reconciling heads or importing extras.

The candidate marker is durable before only the saved original marker is
removed. Concurrent CLI sibling heads survive, including when a sibling has
already consumed the original. If later heads already include the candidate,
retry acknowledges it without announcing the old candidate again or rewinding
current state. Cancellation or process loss after candidate selection can leave
both markers; the same saved request completes the transition after reopen.
Changed checkout/policy or a replaced source directory cannot be acknowledged.

The ancestry bound is 4096 operations, 64 parents each, 4 MiB per source record
and 16 MiB aggregate within the existing 30-second worker deadline. Head scans
admit 64 markers and 128 total entries; only safe empty native locks and exact
recovery staging names are ignored. Original physical files, checkout
bookkeeping and companion state remain unchanged. The returned proof attests
code publication only. Guarded checkout, durable runtime receipts and command
transport remain required before application writes are available.

An unchanged-tree retained reword can now complete only the native checkout
operation pointer. The candidate must preserve exact workspace tree terms and
conflict labels. A trusted complete physical inventory includes dirty, ignored
and untracked content, modes, links and directory identity; current registration
and authorization remain required. The private service guard shares observation
admission and cancels actual worker work before releasing its permit.

The provider captures a bounded canonical checkout witness without writes.
Installation composition must save it with the original request before pointer
completion. Under the original foreground lease and native head lock, completion
rechecks source, extras, indexes, metadata and physical inputs, synchronizes a
single deterministic staging file and atomically selects exact native bytes.
Interrupted staging can resume only an exact prefix; links, replacement and
corruption stop selection. Physical files and native tree-state bytes stay
unchanged. Exact retry accepts original metadata or already selected intended
bytes; a later CLI checkout or external file edit requires explicit recovery.
Cancellation/process loss after selection resumes the saved witness rather than
generating a new operation. This qualifies a provider pointer boundary only;
durable runtime witness/journal composition, tree-changing checkout and command
transport still precede writable controls.

Private server preparation now saves the exact real reword preview, original
request identity, recovery witness and full candidate archive before reserved
retention. A retry resumes that saved archive instead of preparing a replacement
operation. This also works after process loss before retention or before its
acknowledgement, source operation/index loss and Git GC. Retention
acknowledgement keeps the selected commit and archive digest while removing the
pending archive body from private journal state. Pending records cannot proceed
to publication.

The journal admits at most 128 records and 8 MiB, including pending archives and
reserved receipt-growth capacity. It never evicts original requests to admit
another command. Legacy metadata-only records keep their original bytes and
cannot be upgraded to execution evidence. Cancellation and authority loss after
selection preserve the original recovery input. These tests use real local JJ
candidates with fixture-supplied authority and combination/physical selection;
installed registration policy and durable combination authority are unfinished.
No command transport, operation publication or checkout change is enabled by
this composition. Source-extra/index recovery, publication and guarded checkout
still precede writable controls.

Registered preparation context now checks the configured LocalTrusted Admin
principal and resolves the folder and generation through current device
registration. It observes real physical changes with the same bounded observer
as the read API. Active combination and immutable heads come from an independent
trusted owner at the observed physical/JJ workspace; a missing combination never
creates one. Reword protects each immutable head and its ancestors before
candidate writes.

The real CLI folder provider and private device registry qualify this adapter's
registration, physical-read and revocation checks. Original retained replay
still precedes live context, and pending archive retention can resume without a
physical scan after source operation/index loss. The combination owner in these
tests is an isolated fixture; production durable combination ownership, command
transport, source-extra/index repair, publication and guarded checkout remain
unfinished. This adapter enables no writable control by itself.

Device paths, access grants, credentials and active execution journals are not
portable repository records. Ordinary Git/JJ network commands do not transfer
the owned companion ref. Do not assume a normal code push backs up
collaboration.

Repository-wide review persistence and narrowly qualified retained file reviews
are available. A typed WithEvidence command selects the review and its complete
Git evidence closure in one companion CAS. Original file reads require that
selected evidence and never substitute current checkout bytes. Ordinary Git GC
retains the selected closure. This does not qualify portable agent anchors or
the native portable carrier. Indexed local search, recoverable browser code
commands and broader cold full-flow qualification retain separate gates. The UI
and CLI must reject unsupported targets rather than manufacture a repository
anchor. Consult the [current capability table](../reference/capabilities.md) for
the exact boundary.

## Independent conversion

[Conversion](../guides/conversion.md) pins a committed code operation and the
selected metadata, audits their bounded history and exact evidence, and creates
a new repository identity. The destination receives a fresh operation log and an
explicit identity mapping report. Project links keep their original repository
IDs. Source settings, credentials, grants and active execution journals are not
destination authority.

Native destinations stage and verify their closure before manifest publication;
local destinations publish only to a new folder using a no-replace rename. A
private installation journal retains the original source archive and report
across restart. Reading status cannot create a new staging attempt. Unsupported
evidence, signing, code conflicts and non-placeholder copy IDs fail preflight
instead of being discarded. The source and its working files remain unchanged.

Named combination metadata is installation-private and scoped to one repository,
physical workspace, JJ workspace and configured principal. Explicit creation
starts empty; viewing Stacks cannot create first-use setup. Each selected entry
retains its target, immutable boundaries, ordered stack references, merge/WIP
identities and code archive anchor. Changed entries require membership in the
new exact retained archive and increasing generations; unchanged combinations
retain their original anchors. Actual command generation and checkout remain
separate prerequisites. External code operations that no longer match the stored
combination selection require explicit recovery or repair rather than silently
adopting the new physical state.

## Private tree-changing checkout plan

The provider can capture and revalidate an exact checkout plan for an original
retained tree-changing operation. It records the source/candidate workspace
commits and trees, native checkout/tree-state bytes and fingerprints, affected
file content/mode identities and no-follow parent-directory identities. Real
retained Git objects supply the proposed effects; client patches and current
latest history are not execution input. Preparation writes no physical files or
checkout metadata and does not publish code.

This initial preparation profile supports full sparse coverage and resolved
regular/executable files, including binary bytes, additions and deletions.
Symlinks/submodules, conflicts, Unicode/case aliases, file/directory
transitions, dirty affected files and existing untracked/ignored addition
targets are unavailable. Unrelated dirty and ignored files remain intact.
Replacing a file or directory with identical content invalidates its saved plan.

Canonical plan reopening, including after a killed worker, proves only the
provider's original-input preflight. The private server now has an explicitly
created, scoped plan catalog with 128 records, 32 MiB per canonical plan and 64
MiB aggregate. It syncs the original input before the journal selects a
version-4 digest/length reference, under journal-then-plan lock order. Legacy
journals keep their existing bytes and limits. Exact replay cannot replace an
input, reset a terminal receipt or initialize missing storage. Tree-changing
publication admission requires its saved reference, and loading verifies all
original retention/effect identities before future provider revalidation.

Neither saved input nor a journal reference is a completion proof. The private
file installer below handles interrupted physical effects; native tree-state
selection and complete command after-state remain required. Production Stacks
remains read-only.

The scanner can now capture a complete original `PhysicalInventoryV1` for future
interrupted-installation guards. Sorted file fingerprints and directory stamps
reproduce the unchanged scope-bound physical fingerprint, including ignored
files, symlinks and empty directories. The canonical data is bounded to 4097
total records and 8 MiB and contains no file contents or absolute folder path.
Capture uses the registered physical guard's existing authorization, deadline
and shared admission; validation-only guards reject this optional capability.
Provider-owned installation progress governs any later physical writes.
Inventory data cannot authorize normalization of later editor changes or attest
a completed checkout.

The existing private plan catalog now retains the exact original inventory next
to its immutable plan. Journal authentication and complete recovery binding
checks precede catalog access. The body is synced before a reference containing
its digest, byte length and plan digest is selected under journal-then-plan lock
order. Orphan body selection can be resumed only through the original Prepared
request; missing already-referenced data cannot be reconstructed from caller
input. Exact replay retains the original bytes even after new editor work,
without claiming that current physical state is valid.

Inventory-bearing plan catalogs use version 2 and journal catalogs use
version 5. Inventory-free legacy catalogs keep their canonical representation.
The existing 128-plan and 64-MiB aggregate budget includes saved inventories;
the journal still stores only bounded references. New changed-tree publication
admission requires both plan and inventory references. Terminal records cannot
gain new input. These saved references prove durable preparation. The separate
physical-file installer returns its own sealed result; native
tree-state/checkout completion uses the separate provider described below.
Production Stacks stays read-only until complete durable execution is qualified.

## Private retained tree-file installation

The provider can install resolved full-sparse regular/executable effects from
the original saved plan and inventory after exact head publication. It keeps the
native foreground lease, revalidates access/metadata/retained objects and bounds
both the original and maximum intermediate namespace to 4097 records. This does
not preserve dirty affected WIP; the later combination engine owns that work.

Version-1 canonical progress, bounded to 32 MiB, binds the plan/inventory and a
private `.jj/working_copy` staging directory identity. Candidate files and
missing parents are prepared privately. Every move has a synced prior intent.
Originals move to retained backups; candidates then move into empty targets
using atomic no-replace operations. Editor-created targets block without
replacement. No backup is deleted and cross-device effects fail before
working-file writes.

Interrupted replay accepts only exact known source/destination identities,
content, size, mode and modification time. Rename-induced file ctime alone may
change; touched directory timestamps/size are normalized only on exact known
parents while the complete namespace is checked. Unaffected, ignored/untracked
files and backups remain guarded. Partial staging and initial progress writes
resume only exact retained prefixes. Completed replay keeps the installed
inodes. The existing 30-second/64-MiB worker budget can stop an invocation with
saved progress; retry uses that progress without preparing another candidate.

`InstalledTreeFiles` proves physical effects only and retains the original
native checkout/tree-state bytes. The next provider boundary completes native
metadata. Durable combination after-state and journal/transport composition
remain separate required gates. No production writable capability or installed
command is introduced.

## Private native tree-checkout completion

After sealed file installation, native completion stages exact `tree_state` and
`checkout` protobufs and selects a canonical version-1 completion frame in a
separate plan-named private directory. Its 64-KiB bound contains only saved
plan/inventory identities, installed physical fingerprint, private-directory
identity and prepared metadata inode stamps. Original bytes remain retained in
the immutable plan. Partial staging and initial frames accept only exact byte
prefixes; completed staged files retain their timestamps and inode identities.

File-state updates cover only the saved affected paths. Unaffected records and
sparse patterns stay intact, records use native component ordering and signed
millisecond mtimes, and the stale Watchman clock is cleared. The provider does
not load or initialize an upstream working copy or reacquire its foreground
lock. It replaces tree-state before checkout and syncs each selection.

Original-request recovery loads the saved frame and admits only original native
fingerprints or exact prepared replacement bytes/inodes. A selected checkout
with original tree-state is rejected. Fresh full namespace and retained-backup
checks surround both writes and acknowledgement; new editor bytes, policy
changes, replaced metadata, access loss and corruption retain unresolved
evidence. Cancellation keeps admission and foreground coordination until worker
exit. `VerifiedTreeCheckout` proves native and physical completion, without
selecting an application combination or acknowledging its original journal
request. Those execution joins and writable transport remain required.

## Private unchanged-tree execution join

The server can now execute an original retained reword through the private
code/checkout composition. First apply checks the authorized registered context,
original combination selection and complete physical inventory. It durably saves
PublicationUnknown before selecting the original candidate head, then stores the
matching publication receipt and canonical checkout witness before completing
only the operation pointer. The recovered retention commit, archive digest and
candidate operation/view must match the original journal before publication or
pointer completion. A retained key alone cannot select a different archive.
Provider proofs bind each acknowledgement to the original request and saved
witness. Exact pending retries restore saved source, extra and index
dependencies rather than preparing another command.

The private journal reserves 32 KiB of receipt/checkout growth per new local
execution and admits checkout witnesses up to 8 KiB. Witness-bearing catalogs
use version 3. Earlier catalogs remain readable; historical completed/retired
receipts return unchanged before opening a provider or observing new physical
state. Current local publication and verification require typed provider proofs;
metadata test fixtures load historical outcomes explicitly. External edits keep
unfinished checkout discoverable and preserve new bytes. Process-loss tests kill
workers after publication, receipt selection, witness selection and pointer
completion; retry uses the same preview/candidate and saved witness.

First apply of a retained Prepared request resolves registration before reading
source history. It restores the exact archived operation, extras and indexes
under the original foreground lease, then checks the current combination, code
selection and physical inventory. Lost operation/index state does not require a
new preparation. Missing or changed combination state and new editor bytes leave
the original request Prepared without publishing; immutable dependency repair is
separate from head or checkout selection. Revoked registration fails before
repair. Terminal retry returns its historical receipt even if source state has
been lost again, without recreating the missing records.

Unpublished retained reword execution also rechecks current immutable boundaries
against the original source's visible parent graph, including retry while
PublicationUnknown. A newly protected commit or ancestor rejects publication;
hidden history, unrelated boundaries and duplicate/oversized policy inputs do
not grant eligibility. Policy validation is bounded and retains the original
lease/admission through cancellation and authorization loss.

An already-selected original operation can instead be acknowledged after live
policy changes, then finish its guarded checkout. This acknowledges historical
execution; it does not create another rewrite. Informative selected-head status
is not a publication proof: acknowledgement-only recovery checks selection again
under the native head lock and cannot recreate a disappeared candidate.

A typed Published receipt always follows acknowledgement-only recovery, even
when interruption preceded checkout witness persistence. If current selection is
lost, recovery retains that receipt and fails without publishing again.

Registered-folder execution uses the actual device registry, CLI folder provider
and complete scanner guard. Active combination selection remains
fixture-supplied in these execution tests. A simulated retirement outcome is not
proof of an undo engine. This join does not select real combination updates or
qualify first-use setup, tree-changing checkout, command transport/status
endpoints or writable UI controls. These remain required in the approved
delivery plan.

## Private original combination completion join

Coordinated execution first stages the exact provider-derived after-state and
saves its scope/principal/preview/retention-bound digest in the original
journal. An interruption between those selections resumes the same staged body.
Missing selected bodies cannot be rebuilt from caller snapshots. Journal version
6 adds optional private binding and native completion references; earlier
absent-field formats keep their bytes. The 32-KiB execution reservation covers
these bounded references, and neither catalog evicts history to admit a command.

Saving a sealed native proof keeps checkout Required or Blocked. After fresh
provider verification, the journal selects and syncs only the original
combination, then records verified completion last. The lock order is journal
then combination; the legacy path never nests them in reverse. Retry after
selection or acknowledgement loss cannot reselect older state or manufacture new
completion input. Public transitions and legacy finish do not complete bound
requests. Terminal historical replay returns its original outcome.

Real native changed-tree and reword tests qualify proof linkage. Metadata fault
fixtures separately cover the gap between combination selection and journal
acknowledgement; they do not qualify a setup or merge/WIP engine. Production
command transport, provider-derived membership/switching state and cold UI write
flows remain required. These private methods do not expose a new CLI command or
make the application writable.

### Explicit initial stack setup

The private stack executor can prepare a first named workspace from an exact
existing local or already-known remote bookmark. It retains an unpublished merge
commit at that target and a WIP child with the original checkout baseline tree.
Preview leaves physical files, operation heads and checkout unchanged.
Unsnapshotted edits remain on disk and are guarded throughout apply; membership
and switching still need their own complete dirty-work preservation engine.

Registered LocalTrusted Admin authority, the original request journal and its
bound private combination state coordinate publication and native pointer
completion. The first workspace becomes selected before the command is
acknowledged. Interrupted original requests retain the same preview and
workspace identity. This private setup proof enables no HTTP command route or
writable UI capability and does not initialize a workspace during reads.

## Ordinary JJ stack inventory

The ordinary local profile discovers stacks from eligible local bookmarks at one
exact operation and target, independently of saved applied membership.
`POST /v1/local/repos/{repo}/stacks/topology` is a guarded read query that also
works before workspace setup. It considers at most 4,096 bookmarks and 50,000
ancestry steps; incomplete results cannot hide unproven picker entries.

Ordered heads expose same-tip aliases, proven lower boundaries and shared lower
branches. Native merge ambiguity stops linear splitting without erasing cards
above it. The lowest card retains the native graph. Existing lower-card commands
are permitted when this topology proves their membership beneath an applied
head, with ordinary immutable, target and stale-command guards. Discovery never
modifies TOML, membership, merge/WIP commits or working files.

## Local Stacks CLI

`jj-store stack` directly invokes the ordinary Git-backed JJ stack engine. It
shares physical-workspace TOML with the UI and uses native snapshots,
working-copy locks, transactions and descendant propagation. CLI inspection with
`--no-snapshot` and mutation `--dry-run` load one existing operation head
without reconciliation or configuration writes; normal commands snapshot before
resolving selectors. Selection input retains operation/configuration pins and
exact native hunk IDs. Undo/Redo is repository-wide; saved membership is
reconciled only by an explicit confirmed command. Applied-operation warnings
retain native recovery information and return exit 3 rather than retrying.

## Isolated agent workspaces

The paired custom JJ exposes an internal agent-workspace command used by the
LocalTrusted supervisor. It loads an exact operation and revision without
snapshotting dirty source files and checks out only a new named destination.
Creation checks parent and tree; incomplete preparations cannot execute.
Completed turns snapshot only their isolated workspace. Explicit cleanup retains
a bookmark and refuses untracked, ignored or special files.

## Reusable agent conversations

A reusable agent warms independently of code. General chat lazily creates a
personal metadata home on explicit Send. Registered native repositories without
a selected workspace can be materialized through the paired custom JJ; ordinary
registered folders use an isolated JJ workspace. Each conversation, agent and
repository retains its own binding. Selected operations and revisions stay
distinct from the latest isolated snapshot. Dirty source files remain untouched;
no automatic merge, push or cleanup occurs.

Agent coordination uses a separate checkout bound to the conversation metadata
home. Native materialization reuse checks both repository ID and LocalTrusted
socket; local companion checkouts retain the same repository-owned metadata.

## Retiring history scopes and physical status reads

After successful history-service shutdown, drained window scopes are retired
from the retained registry. Failed shutdown keeps recovery state. Pinned query
metadata, operation details and unfiltered bookmark/workspace metadata use the
bounded reader directly; referenced operations still require validation against
the handle's original pin and caller admission.

The private physical status helper compares the complete sparse/ignored
working-tree projection with its operation-pinned baseline. It retains bounded
comparison bytes privately, observes the workspace again after computing counts
and rejects changed witnesses or revoked admission. Observer drain waits for
actual worker leases to exit. These helpers grant no new browser route or
mutation authority.

Native SSH hosts may select an existing known-hosts file outside the vault. The
file stays read-only, strict verification remains enabled, and browser or
repository configuration cannot select its path. A disposable loopback sshd
acceptance covers real transfer, wrong-key refusal and lost-response recovery.

## Original remote embedding

Original Git-backed JJ remote APIs are a separately admitted native writer under
source qualification. Dedicated private transfer state isolates them from vault
backup; immutable readers do not gain mutation authority. Host adoption and real
transport qualification remain separate from source compilation.

`original_remotes::OriginalRepository` requires an explicit `MutationAccess`, an
existing canonical Git-backed workspace and one operation head. `snapshot` only
discovers remotes/bookmarks. `save_remote` checks the discovery configuration
revision under a physical Git configuration lock, deliberately saves the named
endpoint and performs no transfer. It never chooses or replaces origin
implicitly.

`fetch` imports the selected branch into native JJ tracking without a snapshot,
checkout or file write. `review_push` pins one recorded local bookmark/commit,
operation, endpoint and observed destination; `push` rechecks that review before
reserving its durable intent. Divergent ancestry and changed reviews refuse
publication. The existing transfer observation/recovery API retains unknown
outcomes and never sends another push to determine acceptance.

`pnpm test:vault-ssh -- --original` runs the disposable real SSH source profile;
without arguments it retains the backup transport profile. Its isolated fixture
home is beneath a secure parent on Linux so OpenSSH StrictModes stays enabled.
This source proof does not qualify either application host or external
providers.

`pnpm test:vault-https` separately runs a real TLS smart-HTTP Git endpoint for
anonymous reads and scoped token publication on both targets. A disposable CA is
trusted only inside the isolated Linux validation worker and retired afterward;
ordinary product certificate/redirect policy is unchanged. The source profile
includes token replacement and target isolation, not cold application custody.

Native `CommitDivergence` distinguishes an empty remote branch from a missing
local checkpoint. `HistoryReader::checkpoint_divergence`, original
recorded-bookmark counts and `Session::push_divergence` share one bounded graph
reader. Review counts belong to its exact retained intent rather than a later
capture. These read methods never snapshot files, transfer data or move an
application pin.

Embedding hosts use `OriginalRepository::open_readonly` for passive existing
remote/bookmark discovery. It accepts the immutable source grant and retains no
writer capability; save, fetch and publication review refuse before transport.
`OriginalRepository::open` still requires a separately admitted MutationAccess.
Neither constructor snapshots files or initializes the original repository.

Working-copy status remains readable after a metadata-only original fetch. Its
immutable observer proves that the saved checkout operation is an ancestor of
the sole selected head and retains the identical named WC commit, trees and
conflict labels. It rechecks checkout, sparse, ignore, head and physical
witnesses without completing the checkout pointer. A different commit stays
stale even if its tree is unchanged. Preparation and mutation callers continue
to require the strict exact-operation witness.

An initialized remote transfer does not acquire the capture lease. Embeddings
can prepare and count a backup push through an existing immutable
`HistoryReader`; it pins the exact retained checkpoint while a later capture
continues independently. Retained publication validation uses that immutable
path too. The native transfer still owns strict credentials, endpoint checks,
transport/storage fences and durable publication receipts. An absent binding may
initialize explicitly; an existing damaged binding is never replaced.
