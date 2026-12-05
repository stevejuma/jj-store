# M30 public release

| Task | Status      | Depends | Requirements                                                             | Acceptance gate                                                           | Next action                      | Evidence                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| ---- | ----------- | ------- | ------------------------------------------------------------------------ | ------------------------------------------------------------------------- | -------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| M30  | In progress | M0      | JST-ARCH-005,JST-CLI-002,JST-CLI-004,JST-DOC-001,JST-DOC-002,JST-SEC-004 | Cargo, native bundles, Pages and authenticated GHCR release qualification | Complete remaining release gates | E-PUBLIC-RELEASE-001,E-AUTOMATION-GOVERNANCE-001,E-CI-BOOTSTRAP-001,E-CI-FORMAT-001,E-CI-TOOL-001,E-CI-ENVIRONMENT-001,E-CI-FIXTURE-001,E-CI-PIPELINE-001,E-CI-BUNDLE-001,E-CI-BROWSER-001,E-CI-GOVERNANCE-001,E-CI-ACTIONLINT-001,E-CI-STANDARD-001,E-CI-AFFECTED-001,E-CI-CACHE-TRIAL-001,E-CI-HEAVY-001,E-CI-SUITES-001,E-CI-SUITES-FIX-001,E-CI-RUNTIME-TOOLS-001,E-CI-SUITES-MEASURE-001,E-UI-CI-001,E-UI-CI-002,E-UI-CI-003,E-LAPIS-AI-001,E-STORY-PARITY-001,E-STORY-DOC-REVIEW-001,E-CI-SUITES-FIX-002,E-CI-SUITES-FIX-003,E-CI-OFFLINE-GOVERNANCE-001,E-PACKAGE-LICENSE-001,E-PACKAGE-LICENSE-002,E-GIT-CRATE-PINS-001,E-MIRA-012-PIN-001,E-PACKAGE-GIT-PINS-001,E-CLI-GIT-CRATES-001,E-FORMAT-INDEX-REVIEW-001,E-GOV-LINE-LIMIT-001,E-HMAC-KEYINIT-001,E-JJ46-COMPILE-001,E-JJ46-DOCS-001,E-JJ46-HISTORY-001,E-JJ46-DOCS-002,E-JJ46-MARKER-001,E-JJ46-MARKER-002,E-JJ46-WORKSPACE-001,E-JJ46-DISCOVERY-001,E-CONVERSATIONS-NPM-001,E-CONVERSATIONS-NPM-002,E-CONVERSATIONS-NPM-003,E-CONVERSATIONS-NPM-004,E-CONVERSATIONS-NPM-005,E-CONVERSATIONS-NPM-006,E-DEPENDENCY-AUTOMATION-001,E-DEPENDENCY-AUTOMATION-002,E-DEPENDENCY-AUTOMATION-003,E-LOCAL-TEST-AUDIT-001,E-REMOTE-TEST-PR-001,E-CI-LATENCY-001,E-CI-SELECTION-001,E-CI-EVIDENCE-001,E-CI-CLIPBOARD-STABILITY-001,E-CI-ACTIVE-SELECTION-001,E-CI-STORYBOOK-LIFETIME-001,E-CI-SETUP-001,E-CI-TARGETED-SHARDS-001,E-CI-COLD-RESPONSE-001,E-CI-COLD-REFRESH-001,E-CI-STORY-TURN-SELECTION-001,E-CI-STORY-TURN-TYPECHECK-001,E-CI-COLD-PROJECT-ROUTE-001,E-CI-COLD-REACTION-GEOMETRY-001,E-CI-COLD-RESPONSE-CAPTURE-001,E-CI-COLD-REACTION-PRIMITIVE-001,E-CI-COLD-REACTION-STYLE-001,E-CI-QUALIFICATION-001,E-PUBLIC-SURFACES-001,E-UI-CATALOG-HELP-001,E-CI-CAPTURE-TAB-OVERFLOW-001,E-CI-SCHEDULED-FRESHNESS-001,E-CI-CHANGESETS-ACTION-001,E-CI-CHANGESET-ARCHIVE-001,E-CI-IMAGE-WEB-DBUS-001,E-CI-STORYBOOK-ASYNC-WAIT-001,E-CI-RELEASE-PYTHON-001,E-VERSION-PR-APP-AUTH-001,E-S6-UI-TOOLING-001,E-SHARED-DEPENDENCY-ADOPTION-001,E-SHARED-INTENT-CORRECTION-001,E-SHARED-MANAGED-NOTE-001,E-CI-IMAGE-WEB-UV-001,E-CI-RELEASE-PROTOC-001,E-CI-IMAGE-CANDIDATE-ATTESTATION-001,E-CI-IMAGE-DBUS-RUNTIME-001,E-CI-IMAGE-STATE-DIR-001,E-CI-IMAGE-STATE-DIR-002,E-CI-MAIN-IMAGE-PUSH-001,E-CARGO-RELEASE-SURFACES-001,E-CARGO-RELEASE-SURFACES-002,E-CI-RERUN-ARTIFACT-001,E-CI-RELEASE-SELECTION-001,E-CI-MAIN-IMAGE-PROTOC-001,E-CI-RELEASE-ARCHIVE-TIMEOUT-001,E-CI-DOC-REVIEW-SCOPE-001,E-CI-RUSTFS-IMAGE-CACHE-001 |

E-AUTOMATION-GOVERNANCE-001 qualifies the generated release/dependency PR
exception. Dependency-bot PRs now skip specification calls; post-merge static
checks, planned functional tests and publication gates remain; M30 stays In
progress until the full release qualification completes.

M29's paused qualification is a release gate. Publication does not promote other
platform, provider, desktop or replication milestones.

E-CI-BOOTSTRAP-001 records the initial hosted failures, focused repairs and
PR/check/tag protection. Required hosted qualification still precedes merge.

E-CI-TOOL-001 repairs GNU/BSD archive member selection with real verified
upstream archives. Complete hosted qualification remains a merge gate.

E-CI-ENVIRONMENT-001 qualifies CI revision/color fixture isolation and the
remaining Linux mode-cast repair. Fresh complete hosted CI remains a merge gate.

E-CI-FIXTURE-001 qualifies PATH-portable stock fixtures and exact public
migration reference. E-CI-PIPELINE-001 records staged/fail-fast qualification
and resource reuse; E-CI-BUNDLE-001 retains current cold/served-browser and
hosted gaps. E-CI-BROWSER-001 records isolated browser shards, cold lifecycle
repairs and local regression qualification. M30 remains In progress; no merge or
publication gate is promoted. E-CI-GOVERNANCE-001 qualifies the Git/JJ
evidence-baseline repair with local CI-context checks and
missing-evidence/merge-parent regressions. M30 remains In progress; hosted
qualification and the remaining release gates are separate.

E-CI-ACTIONLINT-001 qualifies the pinned Linux workflow-linter installation from
its official release archive. The hosted progress and spec-first checks passed
before exposing this independent installer failure. M30 remains In progress with
the same release and merge gates.

E-CI-STANDARD-001 separates the protected standard merge check from full manual
and release qualification. Earlier references to complete hosted CI as a merge
gate now mean the standard `required` check. M30 remains In progress; the known
heavy shard failure and unrun qualification lanes remain release gaps.

E-CI-AFFECTED-001 qualifies Cargo reverse-dependency selection, conservative
shared-input fallback, exact archived inventories and scoped dependency-cache
writes. Local tooling and archive smoke evidence does not replace hosted cache
reuse or full manual qualification. M30 remains In progress; the known heavy
failure remains unresolved and publication remains disabled.

E-CI-CACHE-TRIAL-001 adds the bounded Linux compilation-cache comparison. M30
remains In progress. A hosted experiment and recorded threshold decision are
required before any normal workflow adopts sccache. Heavy qualification and
publication gaps remain unchanged.

E-CI-HEAVY-001 records the protected merge of PR #1, verified Rust cache reuse
and the first complete manual qualification attempt on merged main. The cache
experiment is deferred at the user's request; normal checks retain rust-cache
alone. The prior heavy failure exposes an obsolete version-1 AgentStore test,
which must enforce the current-only format decision from E-M17-034. M30 remains
In progress; the focused repair and pending heavy lanes do not establish
complete qualification or permit publication. E-CI-SUITES-001 separates six
qualification suites and validates reusable artifact provenance while retaining
complete release gating. It records the user-authorized brief administrator
exception for each verified main push. Independent heavy suites now retain
complete diagnostics and timing evidence. M30 remains In progress: the
Kingfisher identity regression exposed by run 38716420649 and unqualified
downstream lanes are not waived. New hosted timing and standalone-suite results
remain required before claiming measured coverage.

E-CI-SUITES-FIX-001 records the first hosted governance failure and the
behavior-preserving artifact-layout extraction. M30 remains In progress;
complete hosted and standalone measurements are still required.
E-CI-RUNTIME-TOOLS-001 records the missing protocol compiler in the first
parallel runtime build and the scoped CI repair. Structured RustFS counts are
retained. M30 stays In progress pending a fresh complete qualification;
unrelated suites continue after producer failure and their results remain
independent.

E-CI-SUITES-MEASURE-001 records completed parallel coordinator 38730859426, its
successful artifact producers and precise timing/count reporting. All
independent jobs finished; backend/UI failures and cold fixture setup failure
remain qualification gaps. Storage, native platforms, API contracts, profile
restart and Git round-trip passed. Six standalone reruns verify separate
histories and artifact reuse; their recorded outcomes never substitute for the
complete release gate. M30 remains In progress with no publication authorized.
E-UI-CI-001 promotes the unchanged seven-job core UI inventory into affected
standard checks and adds an independent fresh-input UI entry point. Repairs
retain history completions during graph refresh and prompt disclosure access,
and defer automatic refresh while explicit reference pagination completes;
platform-aware geometry and settled focus/layout checks preserve the existing
assertions. M30 remains In progress. Full qualification stays idle during this
repair; prior backend and cold-application failures remain release blockers.
Focused UI and tooling results do not qualify publication or visual baselines.
E-UI-CI-002 records the first hosted core UI run: all three Storybook shards,
static catalog, dual-engine Help and the first application shard passed. The
second application shard exposed an unrequested capture receipt observation. The
test now explicitly inspects the original request through the retained refresh
control, preserving identity and the single-import assertion. M30 stays In
progress pending hosted confirmation and the existing full qualification gaps;
the full heavy workflow remains idle. E-UI-CI-003 records the post-merge Search
save-error race in both main standard checks and manual qualification. A status
read could erase the failed save notice while retaining its dirty draft. The
controller now retains that failure until Cancel or a successful explicit Save;
neither observation nor dismissal replays a command. M30 remains In progress:
the failed standard gate prevented heavy suites from starting, and prior
backend/cold failures remain unresolved.

E-MAIN-LOCAL-REPAIRS-001 records the user-authorized 2026-10-16 completed
main-workspace repair validation and wider failure repairs. M30 retains its
existing status and completion gates; local passes do not establish hosted,
additional-platform, live-provider or visual-baseline qualification.
E-MAIN-PICKER-REPAIRS-001 reviews the reference-read cancellation repair with
status unchanged. Exact unit, direct-consumer and fresh native browser
acceptance retain pinned reads and stale-response rejection. Complete local
qualification, hosted checks and the existing release/platform/visual gates
remain separate.

E-MAIN-SYNC-STORIES-001 supplies fresh combined-parent integration evidence for
the unchanged product tree synchronized with remote main. The complete
1,021-case Storybook inventory passes; failed attempts remain recorded. M30
stays In progress. Complete cold application/profile, final governance and
hosted qualification remain pending; no merge or publication is authorized.

E-MAIN-LOCAL-QUALIFICATION-001 records the complete local qualification
inventory, including source-bound repaired-target Rust proof, exact UI
inventories, real storage, cold renewal and isolated profile restart. Earlier
failures and environment prerequisite repairs remain explicit. Final consuming
documentation and stable-tree tooling results accompany the same evidence. M30
stays In progress: this local proof and the separately identified standard CI
head do not qualify heavy hosted release, other platforms or publication.

E-PR10-UI-READINESS-001 and E-CI-CHAT-END-LAYOUT-001 retain hosted Storybook
failures at otherwise locally qualified heads. Private controls await dismissed
selects. Chat end navigation focuses before scrolling and repeats its end target
after deferred editor layout, retaining the 1-pixel full-draft bound without a
test retry. M30 stays In progress. Fresh required checks must pass on the repair
head; prior local or hosted passes do not substitute for that result.

E-PR10-AUTOCOMPLETE-001 keeps M30 unchanged and traces its hosted failure to
Design Core's deferred selection; the released repair retains provenance. Runs
42894033392/42894033253 retain repaired format/doc-review failures. A stale
local Design Core 0.7 link reproduced the combobox failure; frozen 0.10.1 relink
passed the exact story 4/4. E-CI-DOC-REVIEW-001 records the follow-up receipt.
Fresh CI remains required; no release/platform gate changes.

E-LAPIS-AI-001 records local Lapis AI client/helper adoption and Control V3-only
execution, with exact recovery, bundle and cold compute evidence. This review
retains the current milestone status and its independent qualification gates.
E-STORY-DOC-REVIEW-001 reviews the documentation fingerprints and manuals
against their owning committed source changes. M30 remains In progress; this
maintenance does not promote any provider, release or visual gate.

E-CI-SUITES-FIX-002 restores the documented bounded Storybook sharding for
nested and native validation dispatch, so the unfiltered suite inside aggregate
lanes runs four sequential fresh-browser shards and every shard runs even when
an earlier one fails. Explicit targets and caller-selected shards stay exact.
M30 remains In progress; no hosted-qualification, release or publication gate
changes.

E-CI-SUITES-FIX-003 provisions the protocol compiler in the full local
validation image through its existing apt line, exactly mirroring the hosted CI
embedded-runtime producer, so the aggregate Docker lanes can compile the
Pulsar-dependent embedded runtime. M30 remains In progress; validation-image Git
2.55.0 provisioning for the macOS-qualified native_git family stays a separate
owner decision.

E-CI-OFFLINE-GOVERNANCE-001 mirrors the Docker offline `pnpm store add`
provision onto hosted GitHub Actions setup so the conversation and history
clean-install regressions resolve without network on ubuntu runners. M30 remains
In progress; no publication gate changes.

E-PACKAGE-LICENSE-001 adds the required Apache-2.0 LICENSE.md and NOTICE.md
files for jj-history-service and jj-vault, and refreshes capture, local-compute
and history-client documentation reviews for published sibling pins and the
jj-history publishConfig so Pages and package-check can pass.

E-PACKAGE-LICENSE-002 records the mapped architecture and vault-backup chapter
updates that require LICENSE.md/NOTICE.md on publishable history-service and
vault crates so Spec-first covers E-PACKAGE-LICENSE-001 packaging files.

E-GIT-CRATE-PINS-001 replaces the sibling Cargo paths for `lapis-ai-capture`,
`lapis-ai-runtime`, `lapis-ai-config`, and `lapis-agent-redaction` with the
published git tags. M30 stays In progress. That pin left Mira at `~0.1.1`. The
full release qualification remains open.

E-MIRA-012-PIN-001 raises `@lapismd/mira` from `~0.1.1` to `~0.1.2` after npm
publishes that version. Editor and plugin packages stay on their current ranges.
M30 stays In progress.

E-PACKAGE-GIT-PINS-001 admits those exact published git tags in the release
package check and still rejects every other git dependency. M30 stays In
progress.

E-CLI-GIT-CRATES-001 keeps crates.io publication to the `jj-store` command and
the crates that command links. `jj-history-service`, `jj-vault`,
`tauri-plugin-jj-store`, and `jj-store-embedded-rustfs` stay git-only.
Dependabot's open Cargo updates are combined into one change. M30 stays In
progress.

E-FORMAT-INDEX-REVIEW-001 formats those specification pages and refreshes the
read-index documentation fingerprint after the Cargo.toml dependency bump. M30
stays In progress.

E-GOV-LINE-LIMIT-001 keeps the Dependabot rollup and git-only publication
boundary inside the 400-line governance page. M30 stays In progress.

E-HMAC-KEYINIT-001 imports `KeyInit` for hmac 0.13 SigV4 and cursor signing.
Signatures and stored formats stay the same. M30 stays In progress; jj-lib
0.46.0 still fails to compile in `jj-store-jj`.

E-JJ46-COMPILE-001 updates `jj-store-jj`, the CLI, vault search digests, and
Tantivy segment listing to the jj-lib 0.46 and digest 0.11 interfaces in this
Cargo rollup. Stored formats, signatures, and the git-tag pins stay the same.
M30 stays In progress.

E-JJ46-DOCS-001 refreshes the capture, local, search, and CLI documentation
reviews after that compile fix. The Stacks page names jj-lib 0.46.0. The
recorded JJ 0.45.1 qualification stays in place. M30 stays In progress.

E-JJ46-HISTORY-001 keeps a stock jj 0.45.1 read from writing
`.jj/repo/workspace_store/type`. The local history loader uses the existing
simple workspace store without jj-lib 0.46's compatibility write. Cancellation
still leaves that checkout unchanged. M30 stays In progress.

E-JJ46-DOCS-002 refreshes the local documentation fingerprint after that read
keeps a stock jj 0.45 checkout from gaining a workspace-store type file. The
local guides and the recorded JJ 0.45.1 qualification stay the same. M30 stays
In progress.

E-JJ46-MARKER-001 allows the one-time jj-lib 0.46 workspace-store type marker in
archive and reword snapshots. Other repo bytes stay unchanged. M30 stays In
progress.

E-JJ46-MARKER-002 puts that allowance into the archive and reword tests. Other
repo bytes stay unchanged. M30 stays In progress.

E-JJ46-WORKSPACE-001 opens the jj-lib 0.46 workspace store at `workspace_store`
during vault, cache, attachment, and migration initialization. `repo/index`
remains the commit index directory. M30 stays In progress.

E-JJ46-DISCOVERY-001 keeps history discovery from writing
`.jj/repo/workspace_store/type` on a stock jj 0.45 checkout. The read uses the
existing simple workspace store. Saved files and other repo bytes stay
unchanged. M30 stays In progress.

E-CONVERSATIONS-NPM-001 prepares the independent npm client release path and
updates the Deno-free validator. M30 stays In progress: complete
immutable-source qualification, protected publication and registry/provenance
receipts remain required; no coordinated Rust or application release is
triggered. Detached bootstrap retains exact artifact/Sigstore identity and the
complete heavy qualification gate; explicit artifact reuse requires its
successful canonical source/run/attempt. Registry receipts remain pending.

E-CONVERSATIONS-NPM-002 repairs canonical producer admission for the nested
Conversations npm qualification workflow. M30 stays In progress: all standard,
heavy, package and actual registry gates remain required; the failed initial
qualification and absence of a public artifact remain explicit.

E-CONVERSATIONS-NPM-003 records the complete standard pass and focused repair of
two heavy qualification blockers: safe desktop owner-pipe I/O and generated
contract ordering. M30 stays In progress. Protected source merge, fresh complete
heavy and client-artifact qualification, actual registry verification and the
scoped GitHub release remain required; no failed run supplies a publishable
artifact. Independent Cargo, application, platform and container gates remain.

E-CONVERSATIONS-NPM-003 closes the focused source repair only. The independent
npm client release still requires these pending gates:

- Current-base protected PR #27 checks and source merge.
- Fresh exact-main complete heavy and client-artifact qualification, followed by
  checksummed tarball and verified provenance production.
- Actual npm publication of those identical bytes, registry/signature/consumer
  verification and the package-scoped GitHub release.

M30 stays In progress until its full declared acceptance gate is complete.

E-CONVERSATIONS-NPM-004 closes the unchanged schema compatibility confirmation
from the same completed source contract lane. M30 remains In progress with every
protected merge, full main qualification and actual publication gate above.

E-CONVERSATIONS-NPM-005 records the single hosted Stacks refinement readiness
failure and the completed exact/full-family source repair. The story family now
awaits its actual production lazy view loader while retaining all existing
assertions and diagnostics. M30 stays In progress: fresh protected source
checks, complete main heavy qualification and actual artifact/npm/GitHub
publication remain required. Earlier committed evidence remains unchanged.

E-CONVERSATIONS-NPM-006 records @lapismd/jj-conversations 0.1.0 on npm and
limits that package workflow to its own checks, exact pack, and idempotent
registry verification. A matching tarball succeeds without provenance. A
different tarball fails. Repository-wide heavy qualification stays a separate
gate. M30 remains In progress.

E-LOCAL-TEST-AUDIT-001 records the user-requested complete test audit and remote
Docker selection, with Q-STORY-001/002 temporarily quarantined after full-suite
failures and three unchanged fresh-process focused passes. M30 remains In
progress. Interrupted native runs, enabled-test results and disabled coverage
remain distinct; green enabled lanes do not qualify the quarantined cases or
promote release, platform, provider or distribution gates.

The same audit repairs native journal guard release while retaining all receipt
and process-loss assertions. Q-STORY-001/002 and only the isolated Q-BROWSER-001
resize check remain quarantined; their missing coverage cannot qualify the
original release gates.

The final cold Rust inventory also exposes Q-RUST-002, the individual
literal-filename history case. Its three unchanged exact passes and focused
family pass contrast with the full-workspace Busy failure. All four quarantines
remain explicit coverage gaps; M30 retains its status and original gates.

The enabled final Docker inventory passes after these quarantines: Rust 2491
pass/62 ignored (one new Rust quarantine), Storybook 1046 pass/two quarantines,
app browser 114 pass/one geometry quarantine, Help 20 pass, and ordinary-user
headless desktop/terminal 109 pass/two existing ignores. Catalog units,
real-storage targets, scripts, types and direct lint also pass. Disabled
coverage and independent release/provider/platform gates remain outstanding.

The same audit repairs two standalone validation prerequisites: dependency
boundaries select the full Cargo toolchain, and spec-first receives a
transferred first-parent base without overriding explicit comparisons. Source,
test assertions and qualification policy stay unchanged; the regressions run
through the complete governance/validation lane and both original standalone
commands.

E-REMOTE-TEST-PR-001 preserves current remote dependency/workflow updates while
rebasing the complete test audit. It retains all immutable dependency and audit
evidence and adds patch release intent. M30 remains In progress; hosted CI must
qualify the integrated branch, and the four quarantines retain their separate
missing coverage and re-enable gates.

E-CI-LATENCY-001 records independent CI execution, ordinary execution evidence,
scheduled full validation, freshness health and advisory quarantine diagnostics.
M30 remains In progress. Hosted full execution, native prerequisites, archive
runtime equivalence and latency samples remain outstanding. Narrower PR
selection and product quarantine repairs are not established by local tests.

E-CI-SELECTION-001 records the versioned shadow selection plan and blocking
targeted backend cohort for affected CLI, server and capture closures. M30
remains In progress. Existing broad standard checks remain required; complete
hosted execution, representative selection observations and any later UI skip
promotion remain outstanding.

E-CI-EVIDENCE-001 repairs the targeted gate's profile/path mismatch and removes
the current-profile JUnit before execution so retained reports cannot prove a
new run. M30 remains In progress. The complete hosted required gate, fresh
scheduled qualification and remaining UI lifecycle failures stay outstanding.

E-CI-CLIPBOARD-STABILITY-001 replaces one remount-sensitive browser assertion
with direct polling of the exact clipboard identity while retaining source-story
coverage for copied feedback. M30 stays In progress: hosted confirmation,
remaining UI lifecycle failures, heavy qualification and release gates remain.

E-CI-ACTIVE-SELECTION-001 promotes schema version 2 domain decisions to the
stable pull-request gate by explicit user authorization. Full standard and heavy
workflows remain manually dispatchable and shared/unknown inputs remain broad.
M30 stays In progress: hosted active-selection observations, manual heavy
qualification, remaining lifecycle failures and release gates are still
outstanding.

E-CI-STORYBOOK-LIFETIME-001 bounds one Chromium process to one quarter of a
displayed Storybook shard while preserving the three-job gate and complete,
disjoint twelve-way coverage. M30 stays In progress: hosted confirmation for
this and the parent clipboard repair, heavy qualification and release gates
remain.

E-CI-SETUP-001 assigns formatting, tooling and governance the smallest complete
setup capability while retaining full/archive qualification profiles. M30 stays
In progress: hosted cold/warm timing and all outstanding qualification gates
remain unchanged.

E-CI-TARGETED-SHARDS-001 compares the integrated stack's two-shard baseline with
a complete four-partition hosted trial. The trial reduced the slowest test
command but increased total runner use and complete PR wall time, so two shards
remain selected. M30 stays In progress: the dispatched integrated full
qualification and release gates remain outstanding.

E-CI-COLD-RESPONSE-001 repairs two of five cold failures; three remained, while
E-CI-COLD-REFRESH-001 passes the external-publication timeout repair.
E-CI-STORY-TURN-SELECTION-001/E-CI-STORY-TURN-TYPECHECK-001 select the exact
accessible turn identity and pass hosted checks. E-CI-COLD-PROJECT-ROUTE-001
passes the operation-pinned project/document gate. Reaction geometry, other cold
failures and complete release qualification remain open.

E-PUBLIC-SURFACES-001 qualifies Pages, workflows, bounded image tags and eight
checksummed native assets. E-CI-SCHEDULED-FRESHNESS-001 proves scheduled health;
E-DEPENDENCY-AUTOMATION-004 records unchanged Design Core 0.10.1 compatibility;
E-CI-IMAGE-WEB-PLAYWRIGHT-001 records the missing hosted Chromium prerequisite.
M30 remains In progress until exact-source GHCR and final release qualification.

E-S6-UI-TOOLING-001/E-UI-VISIBLE-NAMES-001: Storybook 1047/0/2, web 114/0/1
(E-DEPENDENCY-AUTOMATION-006, E-CI-COLD-BRANCH-GIT-001).
E-DEPENDENCY-AUTOMATION-007/010/011/015 retain compatible updates/held majors.
E-CI-RELEASE-PROTOC-001/E-CI-IMAGE-STATE-DIR-001/002: archives/fresh state.
E-CI-MAIN-IMAGE-PUSH-001/E-CI-MAIN-IMAGE-SCAN-001/E-CI-RERUN-ARTIFACT-001/
E-CI-POLICY-SELECTION-001: main images/light PRs; image/release still await.
<!-- generated-navigation -->

## Pages

- [history](history/index.md)
