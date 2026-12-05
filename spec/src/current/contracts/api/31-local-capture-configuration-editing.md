# Local capture configuration editing

JST-API-001 includes installation-scoped `GET /v1/local/capture/settings` and
`POST /v1/local/capture/settings`. Only current LocalTrusted Admin authority may
read roots or save configuration. Bodies are strict, actor-free version 1 and
carry the exact saved-file revision plus typed capture configuration. A save
replaces only `agent_capture` under the shared settings-file lock; it preserves
unrelated TOML values and detects stale file revisions, including concurrent
search editing. Bounded same-directory atomic replacement and file/parent
synchronization precede acknowledgement. A failed acknowledgement is an unknown
outcome: clients retain their draft and compare a fresh saved configuration
before retrying. Loaded-effective settings and activation-required state are
distinct from saved configuration and runtime health. The API never executes an
agent or exposes a generic filesystem/config editor.

Configuration observations and saves MUST remain available while transcript
inspection occupies the runtime control gate. They use bounded file reads and
the shared settings-file lock independently from capture journals, spools or
worker command ownership.

Capture configuration accepts the two Codex profiles, separate Cursor Desktop
and CLI transcript profiles, and OpenCode read-only API (at most five selected
profiles). Harness settings carry an optional endpoint only for OpenCode; that
profile requires an explicit credential-free literal-loopback root URL and no
filesystem roots. Cursor profiles expose resolved roots and independently
qualified product versions. Existing saved/effective revision, conditional-save
and explicit activation semantics remain unchanged. Export is not editable or
enabled.

Grouping harness controls into shared presentation rows MUST preserve each
profile's independent enablement, roots or endpoint in the saved draft. Opening
or closing a harness row performs no configuration save or capture command.

Configured runtime coverage supports up to five independently qualified product
profiles. Cursor sources use cached ordinary coverage and repository binding,
but never advertise an inactive-history import target. OpenCode endpoint errors
do not turn the entire capture service unavailable. Source GETs remain cached
and perform no live directory scan or endpoint request.

Saved capture configuration may be activated through the shared runtime reload.
The capture owner drains before replacement; source generations, policy, spools
and original import receipts remain retained. Busy or failed drain cannot start
a second capture writer. Loaded settings remain effective until replacement is
ready, and hidden client drafts are never reset by reload observations.

E-CI-CAPTURE-TAB-OVERFLOW-001 changes only browser-test navigation scaffolding
when responsive fitting moves a tab into `More`. Capture requests, identities,
receipts, settings revisions, error recovery and every JST-API-001 contract
remain unchanged.

## Independent local history

The separate `local_capture_history_import` capability exposes the installation
history manager through `/v1/local/capture/history`. A default-off settings
command grants bounded read-only discovery independently of live capture.
Discovery returns paged repository-bound source metadata and opaque selectors.
Preview start, page and cancel use an installation-owned, expiring selection.
Import requires the exact completed preview and a caller-retained request ID for
a new intent. Inspection reads the original durable outcome. A retry may omit
the expired preview handle for a previously accepted request. Every operation
uses admitted LocalTrusted Admin and current native repository policy.

## Hosted history uploads

JST-API-001 adds authenticated repository-scoped history import capability,
binary upload, preview page and cancel, confirmation and exact-request status.
Current Write is required before reading the body and again before publication.
Upload and preview authorize no write. The server bounds upload and preview
size, deletes raw bytes after processing, and retains only sanitized entries and
opaque handles. A lost confirmation retains the original request identity.
Unknown status does not prove rejection. On an unavailable or timed-out
confirmation, retain the original request identity and inspect its receipt. The
server MUST evict a resident preview immediately when asynchronous parsing
finishes with a definitive error, releasing upload capacity even when the client
disconnects. A separate bounded set of at most four expiring error tombstones
preserves the original error for the first authorized page request; that request
consumes the tombstone and later use of the opaque handle is stale. After
receiving a preview handle, the CLI MUST best-effort cancel that exact handle
before returning any definitive page rejection, identity or bounds failure,
incomplete pagination or local preview deadline. Cancellation failure does not
replace the original preview error, and the cleanup request uses a separate
two-second bound below the normal request timeout. Unknown confirmation outcomes
keep their request identity and are not treated as abandoned previews.
