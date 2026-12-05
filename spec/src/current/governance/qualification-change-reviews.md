# Qualification change reviews

E-CI-AFFECTED-001 adds conservative Cargo-based standard selection and
source/package/inventory validation to JST-ARCH-005. Invalid graphs, incomplete
partitions and unexpected skips fail closed. PR caches stay in GitHub's isolated
scope; arbitrary qualification sources cannot write shared-main caches.
JST-GOV-003/004/011 retain same-change evidence and M30 review. No product API,
publication authority, generated automation exception or heavy gate is changed.

E-CI-CACHE-TRIAL-001 adds a bounded, explicitly dispatched JST-ARCH-005 cache
experiment. It leaves routine protected checks and manual heavy qualification
unchanged. Three warm samples per backend, exact inventories and passing tests
precede the measured adoption decision; no test-pass cache is introduced.

E-CI-RELEASE-PROTOC-001 extends the existing JST-ARCH-005 compiler prerequisite
to every qualified native archive lane. The cross-platform installer is pinned,
reported before compilation and covered by parsed workflow regression. Source
admission, full qualification, package/image authority and M30 gates remain.

E-CI-RELEASE-ARCHIVE-TIMEOUT-001 extends only the qualified archive job ceiling
from two to four hours after a cold macOS Intel build spent 103 minutes on the
main binaries and timed out during its separate embedded RustFS build. Parsed
workflow regression pins the new ceiling; every platform, archive assertion,
failure rule, dependent publication gate and M30 status remains unchanged.

E-CI-RELEASE-ARCHIVE-TIMEOUT-002 extends that ceiling from four to eight hours
after the exact v0.4.0 release source completed every qualification lane and
three native archives, but macOS Intel reached 240 minutes while compiling its
embedded RustFS runtime. The parsed regression pins the new ceiling; source
admission, platform matrix, archive assertions, fail-closed publication gates
and M30 status remain unchanged.

E-CI-MAIN-IMAGE-PROTOC-001 applies the same pinned compiler prerequisite to both
development-image architecture lanes after a real two-architecture failure. The
parsed workflow regression preserves ordering; source admission, container
acceptance, scanning, registry identity, signatures and M30 gates remain
unchanged.

E-CI-IMAGE-CANDIDATE-ATTESTATION-001 retains JST-ARCH-005 container provenance.
Disposable candidate builds disable provenance and SBOM attestations because the
local Docker exporter cannot load their manifest lists. Registry pushes retain
max provenance, SBOMs, architecture signatures and signed multi-arch indexes.

E-CI-RELEASE-SELECTION-001 narrows only the explicitly enumerated release, image
and change-selection tooling inputs under JST-ARCH-005. Always-running policy
checks and exact selector regressions remain; mixed, unknown, main and
qualification inputs fail closed to their broader surfaces. No publication
authority, artifact content or release qualification is changed.

E-CI-MAIN-IMAGE-SCAN-001 changes only the development publisher's scan admission
under JST-ARCH-005. Container acceptance remains blocking, scan findings remain
visible and qualified release publication retains its independent blocking scan.
No release qualification or `latest` authority is promoted.

The read-only native SSH trust-file profile retains E-VAULT-BACKUP-027 as a
separate transport receipt. Loopback proof cannot promote M34.5 beyond Partial
or substitute for host/provider and cold application acceptance.

JST-LOCAL-008 original remotes use separate mutation admission and private
state. M34.9 source, real transport and cold host evidence remain independent.

The original SSH source lane is opt-in through the managed validation runner.
Its private Linux fixture parent retains OpenSSH StrictModes; source proofs do
not substitute for cold Desktop/hosted or external-provider acceptance.

E-FORGE-CREDENTIAL-REPLACE-001 maps explicit native token replacement and
concurrent account/credential guards to JST-FORGE-007 and M31; host adoption and
live-provider gates remain separate.

E-CI-RELEASE-NOTES-VERSION-002 strengthens JST-ARCH-005 release-note regression
coverage across coordinated versions and retains every archive, image and crate
assertion through generated version-PR updates. Runtime generation, publication
authority and all release gates remain unchanged; M30 stays In progress.

E-CI-CONSUMED-RELEASE-INPUTS-001 applies unchanged JST-GOV-004 to the five
release notes consumed by the 0.3.0 candidate. Exact bytes and SHA-256 digests
remain readable through the existing archive map without changing historical
evidence payloads, task gates, release intent or publication authority.

E-CI-CONSUMED-RELEASE-INPUTS-002 applies the same JST-GOV-004 archive contract
to the hosted history-import note consumed by the 0.4.0 candidate. Its exact
bytes and SHA-256 digest remain readable through the existing archive map; no
Changeset is restored, so release intent and publication authority are
unchanged.
