# jj-store

## 0.4.0

### Minor Changes

- [#134](https://github.com/stevejuma/jj-store/pull/134)
  [`0e6e9c0`](https://github.com/stevejuma/jj-store/commit/0e6e9c0811e5270755147ae945ee8d509a634ca2)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Import Codex CLI, Cursor,
  and single-session OpenCode transcripts into hosted repositories through the
  JJ CLI or the repository Agents view. Review the sanitized preview before
  confirming the read-only snapshot.

## 0.3.0

### Minor Changes

- [#127](https://github.com/stevejuma/jj-store/pull/127)
  [`237c32a`](https://github.com/stevejuma/jj-store/commit/237c32ab8962187415a254f40389f1469872a124)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Add an opt-in local
  session importer for Codex CLI, Cursor, and OpenCode. Preview sanitized
  conversations in Capture settings and save read-only snapshots to their
  verified repositories.

- [#119](https://github.com/stevejuma/jj-store/pull/119)
  [`ab855cf`](https://github.com/stevejuma/jj-store/commit/ab855cf4c6d5b848db06236f05ade6dafb7b3d64)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Add immediate and
  scheduled verified native backups, immutable R2 restore points, live server
  backup status and an offline fully verified restore command.

### Patch Changes

- [#117](https://github.com/stevejuma/jj-store/pull/117)
  [`6895aa9`](https://github.com/stevejuma/jj-store/commit/6895aa9dc72938dd000af69e7384ee14bb2f58cf)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Bundle embedded RustFS
  and add an automatically initialized reverse-proxy hosted profile for
  first-party Coolify deployments.

- [#128](https://github.com/stevejuma/jj-store/pull/128)
  [`d0cd04f`](https://github.com/stevejuma/jj-store/commit/d0cd04f11f62515c3bb272ed75c7e7c396edcc49)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Expose authenticated
  Server and Agents settings, add independent operator configuration authority,
  and bundle the first-party agent runtimes in hosted images and release
  archives.

## 0.2.0

### Minor Changes

- [#20](https://github.com/stevejuma/jj-store/pull/20)
  [`d6ce820`](https://github.com/stevejuma/jj-store/commit/d6ce82059c8dd891a4b5da38bf6627ad5d6660a0)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Expose headless capture
  readers, privacy and progress without application dependencies while keeping
  existing default spool and publication APIs.

- [#20](https://github.com/stevejuma/jj-store/pull/20)
  [`4f47395`](https://github.com/stevejuma/jj-store/commit/4f473954c189778ded7956e66d67067bdb0b1210)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Expose injectable
  collaboration store interfaces and focused shared library engines, Git and
  native providers, and independently named per-store factories.

- [#20](https://github.com/stevejuma/jj-store/pull/20)
  [`f5d01bd`](https://github.com/stevejuma/jj-store/commit/f5d01bd309aceb2216c0b60e112d8071a6b1e615)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Expose durable prompt
  coordination through injected host ports and migrate existing conversation
  dispatch while retaining stable receipts and no-replay behavior.

- [#20](https://github.com/stevejuma/jj-store/pull/20)
  [`4fe932a`](https://github.com/stevejuma/jj-store/commit/4fe932a8cedccc15012c700b619067885c3f8c9a)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Add confirmed repository
  removal in General settings. Local repositories are unregistered while their
  folders remain intact. LocalTrusted administrators can permanently delete
  managed native server repository objects with durable interruption recovery
  and repository-scoped storage fencing.

- [#20](https://github.com/stevejuma/jj-store/pull/20)
  [`f595429`](https://github.com/stevejuma/jj-store/commit/f595429d7ad218d5da3237038b5d15be41cb018f)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Add headless conversation
  stream primitives with injected privacy, consumed by the existing agent
  supervisor while preserving capture and delivery contracts.

- [#20](https://github.com/stevejuma/jj-store/pull/20)
  [`7e4b33f`](https://github.com/stevejuma/jj-store/commit/7e4b33f66c1485d4fcab7fde45130e84cf2b3e0a)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Extract standalone Git
  collaboration persistence, independent named factories for five stores, and a
  focused stock-JJ evidence integration feature.

- [#20](https://github.com/stevejuma/jj-store/pull/20)
  [`bc8af11`](https://github.com/stevejuma/jj-store/commit/bc8af11b79abf87c73a9588763af570e8c9a9493)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Add an independent typed
  conversation client and reuse exact mention and delivery projections through
  its public built exports. Native receipts and no-replay boundaries remain
  unchanged.

### Patch Changes

- [#20](https://github.com/stevejuma/jj-store/pull/20)
  [`40efe86`](https://github.com/stevejuma/jj-store/commit/40efe86c290a74a3af57e9cb09c318daa06a5e11)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Add an optional
  host-admitted Tauri bridge for operation-pinned local JJ history and diffs
  with scoped handles, empty default permissions and owned cancellation.

- [#1](https://github.com/stevejuma/jj-store/pull/1)
  [`0d4ddb1`](https://github.com/stevejuma/jj-store/commit/0d4ddb10280e4c93e31bb9ce8d1ee1873b55f8ff)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Gate expensive CI behind
  fast checks and split cold browser qualification into isolated parallel
  shards, profile persistence and the original Git-cycle fixture. Fix idle
  settings polling and task reaction freshness, and keep browser acceptance
  aligned with current controls and immutable operation selections. Allow
  ordinary graph queries to reclaim idle code-index cache slots while preserving
  shared quotas and active writer and reader locks. Split Storybook,
  served-browser, Help and catalog acceptance across independent jobs. Restore
  exact prompt context rendering and retained task-list scrolling. Retain
  browser history and index query context through guarded recovery, refresh
  Capture when reopened, and load standalone grammars for captured source
  readers. Consume the released Design Core mobile shell cleanup. Keep restored
  conversion receipt observation idle between matching events. Reuse prepared
  artifacts and install only each browser job's required tools.

- [#8](https://github.com/stevejuma/jj-store/pull/8)
  [`ec5075c`](https://github.com/stevejuma/jj-store/commit/ec5075c657fd32fb37e16cc521243e76b64dacf7)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Require affected core UI
  acceptance in PR checks and provide an independent UI build-and-test workflow.
  Preserve history completions during graph refresh, keep prompt disclosures
  clickable, and keep automatic refresh from interrupting reference pagination.
  Stabilize cross-platform UI checks.

- [#20](https://github.com/stevejuma/jj-store/pull/20)
  [`d26b8c8`](https://github.com/stevejuma/jj-store/commit/d26b8c8ea955403e60e51d9a730f391fb50d4396)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Document each crate's
  role and usage entry points, add missing helper overviews, and keep detailed
  desktop development guidance in the documentation.

- [#61](https://github.com/stevejuma/jj-store/pull/61)
  [`8ada0ff`](https://github.com/stevejuma/jj-store/commit/8ada0ffc38b72d2826d756ad11be4333d49df63f)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Add a browser development
  mode for the desktop UI with macOS layout, real local backend data and hot
  reload. Separate host presentation from optional native terminal, glass,
  window-dragging and sleep-prevention capabilities.

- [#56](https://github.com/stevejuma/jj-store/pull/56)
  [`a06ece6`](https://github.com/stevejuma/jj-store/commit/a06ece622f1d20fec7c194c99e5aa3cd9bf12943)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Group Store stories by
  product domain and separate adjacent Help navigation rows.

- [#20](https://github.com/stevejuma/jj-store/pull/20)
  [`4738a27`](https://github.com/stevejuma/jj-store/commit/4738a27cfd8aa35fb7d4125a91cb77e84dbdfdcd)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Preserve full-width
  history values across the native JS boundary using bounded versioned JSON text
  envelopes and export the owned contract schema for clients.

- [#20](https://github.com/stevejuma/jj-store/pull/20)
  [`9838bba`](https://github.com/stevejuma/jj-store/commit/9838bbaeac71c1b891668a5ba5981017a1575336)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Synchronize restored
  files and storage migrations through readable directory handles on Linux.
  Preserve exact source and sibling pins when Docker validation runs from a
  separate Jujutsu workspace.

- [#20](https://github.com/stevejuma/jj-store/pull/20)
  [`6bbfa31`](https://github.com/stevejuma/jj-store/commit/6bbfa311a9425b924b7e5d21424873a6dc5dbbd5)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Expose the existing
  pinned local JJ history and diff readers through the focused `local-history`
  Cargo feature without native storage or application runtimes.

- [#10](https://github.com/stevejuma/jj-store/pull/10)
  [`1a5d8cb`](https://github.com/stevejuma/jj-store/commit/1a5d8cbc6bc2c0ca6a4cdd157f70fb6fb1f4b7b2)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Repair Settings control
  accessibility, divided-row spacing, unavailable diff presentation and Markdown
  link contrast across application themes. Restore development command package
  selection and keep validation fixtures aligned with the forge integration and
  released scanner. Allow repository Settings category changes while retaining
  the exact owner of pending actions; keep repository and historical selection
  changes guarded. Keep bookmark and revision selections responsive when initial
  route reads are still finishing, while retaining graph/detail loading and
  guarded owners.

- [#20](https://github.com/stevejuma/jj-store/pull/20)
  [`4bd2f41`](https://github.com/stevejuma/jj-store/commit/4bd2f4104d8e34b8ee7258d7f7c83e345ae8c3f3)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Consume the independent
  native Agent Redaction library while preserving capture policy identities,
  canonical records, public adapter signatures and recovery.

- [#55](https://github.com/stevejuma/jj-store/pull/55)
  [`d4c559b`](https://github.com/stevejuma/jj-store/commit/d4c559bacf13d84975e8e7c878e1129fa028b596)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Publish the maintained
  Storybook with the specification and attach checksummed standalone jj-store
  server executables to qualified GitHub releases. Publish scanned
  multi-architecture main images under bounded source and rolling tags.

- [#32](https://github.com/stevejuma/jj-store/pull/32)
  [`ed30546`](https://github.com/stevejuma/jj-store/commit/ed30546e5e95023794223f1e158b27231d76eb21)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Fix historical query
  index merging, native RPC TLS provider initialization, and capture journal
  lock release without changing identities, authorization, or storage formats.

- [#20](https://github.com/stevejuma/jj-store/pull/20)
  [`57b2c3f`](https://github.com/stevejuma/jj-store/commit/57b2c3f996733d55b40fa59239de6af7804b3524)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Delegate read-only
  session acquisition to Lapis AI while preserving capture identities, Cursor
  admission and recovery formats.

- [#20](https://github.com/stevejuma/jj-store/pull/20)
  [`ebae5b3`](https://github.com/stevejuma/jj-store/commit/ebae5b359b12263eb7d1cd3d006e335f36bce6e5)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Expose default-settings
  read-only JJ workspace discovery and existing metadata carrier construction
  through owned library interfaces; reuse them in the CLI.

- [#9](https://github.com/stevejuma/jj-store/pull/9)
  [`64790b2`](https://github.com/stevejuma/jj-store/commit/64790b2b28df43a75974feab7b4ca31bde193eca)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Keep failed Search save
  notifications visible while their drafts remain unresolved, even when a
  background status refresh succeeds.

- [#20](https://github.com/stevejuma/jj-store/pull/20)
  [`bc5a75a`](https://github.com/stevejuma/jj-store/commit/bc5a75a6fcf5aa1ee97240a3b289c5f280a3d892)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Separate shared read
  budgets, errors and worker admission from native query execution while
  preserving public paths and wire formats.

- [#20](https://github.com/stevejuma/jj-store/pull/20)
  [`4e7c922`](https://github.com/stevejuma/jj-store/commit/4e7c92231ce3807b2d5076cefb6c87977c901727)
  Thanks [@stevejuma](https://github.com/stevejuma)! - Add an independent typed
  history client derived from the native Rust schema, with bounded lossless text
  frames and an optional Tauri invocation entry.

## 0.1.0

Initial experimental native JJ storage, projects, collaboration, agent/review
records, workflows, browser UI and rebuildable custom-data indexes. Distribution
includes coordinated Cargo packages, complete Linux/macOS command-line bundles,
an authenticated external-RustFS image and published specifications.

Qualification limits remain in the milestone ledger. Subsequent notes are
generated through Changesets.
