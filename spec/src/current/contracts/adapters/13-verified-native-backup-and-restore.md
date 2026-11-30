# Verified native backup and restore

JST-ADAPT-006 keeps native authority on the configured primary store. A backup
worker binds an internal read-only repository capability, captures one checked
manifest-selected closure and copies it asynchronously. Publication never waits
for destination I/O, backup retry or restore-point selection. Browsers receive
status from the server and never receive R2 credentials or contact backup
storage.

## Immutable restore points

Each attempt writes ordinary native keys beneath a fresh restore-point prefix.
The existing native-copy primitive transfers all selected code, AgentStore,
ReviewStore, WorkStore, WorkflowStore, Git, thread, reaction, replication and
WAL/control records. It installs that restore point's exact manifest after every
other object, reopens the namespaced copy and verifies the recovered snapshot.
The service reauthorizes the internal read capability before capture and after
destination verification.

The destination wrapper reads every applied, pre-existing or uncertain object
back before recording it. A sorted immutable inventory binds:

- backup target identity without credentials;
- repository, authority epoch, WAL position and the complete operation-head set;
- exact manifest digest; and
- every ordinary native key, byte length, SHA-256 digest and destination object
  version.

An immutable certificate binds the inventory digest and verification time. The
stable `latest-verified` record binds the certificate digest and advances with
an atomic destination-version compare-and-swap only after object readback,
native recovery, inventory publication and certificate publication succeed.
Unknown pointer outcomes are reconciled by exact readback. A competing newer
point is retained; a different authority epoch is an explicit conflict.

## Scheduled service ownership

The process prepares bounded backup targets only after authoritative storage and
the installation registry are available. Each target runs immediately and then
on its configured interval. It enumerates installation-owned repositories,
copies them serially and retries a failed repository with bounded exponential
backoff. Transfer failure marks live status degraded but does not stop native
reads or publication. Shutdown cancels and joins backup workers before embedded
RustFS is stopped.

An offline administrative capture MAY run the same checked transfer for one
explicit repository and configured target without starting the HTTP listener. It
acquires the installation lock, opens the configured native primary through the
ordinary service boundary, verifies the immutable destination point and leaves
the source manifest and objects unchanged. This one-shot path supports a
deliberate primary-store migration without making backup I/O part of serving.

Hosted configuration MAY add one R2-compatible `wal-copy` target from process
environment variables without rewriting `server.toml`. Access key, secret key
and optional session token remain process memory only. RustFS stays the primary
store, the R2 bucket stays private and reverse-proxy HTTPS remains independent
from S3 transport HTTPS.

## Offline restore

Restore requires an offline destination that can acquire the installation
storage lock. It reads no bucket listing. Selection starts at `latest-verified`
or an explicit immutable certificate, then checks pointer, certificate and
inventory identities and digests. Every inventory entry must still have its
recorded destination version, byte length and SHA-256 digest.

Restore conditionally installs immutable objects first and the certified
manifest last. Existing byte-identical objects are accepted; a conflicting key
is fatal. The destination is then reopened through the native service boundary,
the complete recovery closure is verified, current read authorization is
rechecked and the recovered epoch, position, manifest digest and complete head
set must equal the certificate. A singular operation in compatibility status is
informational only; the full `heads` field is authoritative.

## Qualification

Protected warnings-as-errors builds MUST compile the backup and restore
regressions before deployment. A failed hosted build keeps M8a.5 and M8a.6 in
progress; real R2 transfer, offline embedded-RustFS restore and production
acceptance remain separate required gates.
