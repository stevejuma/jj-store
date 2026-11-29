---
schema: 1
id: E-HOSTED-IMAGE-001
---

# E-HOSTED-IMAGE-001

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-IMAGE-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M8a.12
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-COMPAT-003
- JST-COMPAT-005
- JST-DOC-003
- JST-SEC-004
- JST-SEC-006
- JST-UI-010
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-11-29
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- .changeset/cool-dingos-host.md
- .github/workflows/publish-main-image.yml
- .github/workflows/publish-release.yml
- Dockerfile
- crates/jj-store-cli/help/server-config.md
- crates/jj-store-cli/help/server.md
- crates/jj-store-cli/src/server_commands.rs
- crates/jj-store-cli/tests/server_executable.rs
- crates/jj-store-server/src/installation.rs
- crates/jj-store-server/tests/local_installation.rs
- deploy/coolify/README.md
- deploy/coolify/docker-compose.yml
- docs/licenses/NOTICE.md
- docs/maintenance/coverage.json
- docs/site/cli/jj-store.md
- docs/site/getting-started/hosted.md
- docs/site/getting-started/install.md
- docs/site/reference/capabilities.md
- docs/site/reference/configuration.md
- docs/site/reference/environment.md
- docs/site/technical/lifecycle.md
- mkdocs.yml
- scripts/container-acceptance.py
- scripts/release.test.mjs
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/contracts/architecture/33-hosted-rustfs-image.md
- spec/src/current/contracts/architecture/SUMMARY.nav.md
- spec/src/current/contracts/architecture/index.md
- spec/src/current/contracts/cli/40-public-installation.md
- spec/src/current/contracts/compatibility/02-requirements.md
- spec/src/current/contracts/documentation/03-delivery-and-validation.md
- spec/src/current/contracts/documentation/14-hosted-deployment.md
- spec/src/current/contracts/documentation/SUMMARY.nav.md
- spec/src/current/contracts/documentation/index.md
- spec/src/current/governance/06-verification-scope.md
- spec/src/current/progress/M8a/index.md
- spec/src/current/verification/compat.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-server/tests/local_installation.rs#hosted_initialization_is_atomic_private_and_proxy_ready
- crates/jj-store-cli/tests/server_executable.rs#hosted_init_command_creates_the_container_profile_without_exposing_credentials
- crates/jj-store-cli/tests/server_executable.rs#standalone_version_flag_exits_successfully
- scripts/release.test.mjs#container images retain the paired embedded RustFS runtime
- scripts/container-acceptance.py#run
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
CARGO_INCREMENTAL=0 pnpm dev:cargo -- test -p jj-store --test server_executable standalone_version_flag_exits_successfully --locked -- --exact
```

**Notes**

The exact standalone CLI regression passes 1 test. Before the fix,
`jj-store --version` printed the correct version but exited 2 because Clap's
display-version outcome was treated as an error.
<!-- /run -->

<!-- run -->
### Run 2

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
CARGO_INCREMENTAL=0 pnpm dev:cargo -- test -p jj-store-server --test local_installation hosted_initialization_is_atomic_private_and_proxy_ready --locked -- --exact
```

**Notes**

The exact regression itself passes 1 test with 0 test failures, proving atomic,
private hosted initialization, embedded RustFS ownership and the proxy-ready
configuration. The managed wrapper then exits 1 because free workspace storage
is 29.9 GiB against its 30.0 GiB safety floor. The repository-owned cleanup
path was applied and the same result reproduced; the diagnostic was retained
rather than weakened.
<!-- /run -->

<!-- run -->
### Run 3

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
node --test scripts/release.test.mjs
```

**Notes**

All 9 release-structure tests pass, including the exact paired embedded RustFS
payload, port 8080 and `serve-hosted` image entry point in both publication
workflows.
<!-- /run -->

<!-- run -->
### Run 4

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
docker build --platform linux/amd64 -t jj-store:candidate-hosted .
python3 scripts/container-acceptance.py jj-store:candidate-hosted
```

**Notes**

A disposable amd64 Debian 12 build produced both binaries with no requirement
newer than GLIBC 2.34. Image
`sha256:d2e79a5d06a049ca280cbe0b0c9b74f3807d33008382ac96c405d123333b303e`
passes the non-root, read-only-root, dropped-capability acceptance with its
embedded RustFS, private proxy HTTP, UI and Help. A second cold container opens
the same volume without `JJ_STORE_OPERATOR_TOKEN`, preserves the exact
configuration and exits cleanly.
<!-- /run -->

<!-- run -->
### Run 5

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
docker run --rm --platform linux/arm64 ... cargo build --release --locked -p jj-store --bin jj-store
docker run --rm --platform linux/arm64 ... cargo build --manifest-path runtime/embedded-rustfs/Cargo.toml --release --locked
```

**Notes**

The native arm64 server binary completed in 22m25s after bounding Cargo to one
job. The paired RustFS build reached its RustFS storage and DataFusion layers,
then saturated the local Docker Desktop VM while linking and left the engine
API unresponsive. Only the disposable build client was terminated; Docker
Desktop was not restarted because it is shared with unrelated containers. The
named build volumes are retained. The native arm64 publication runner and its
mandatory container acceptance remain the closing gate.
<!-- /run -->

<!-- run -->
### Run 6

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
pnpm format:check
```

**Notes**

The exact formatting gate passes after applying Prettier only to the ten hosted
image files named by the first run. Rust formatting also passes.
<!-- /run -->

<!-- run -->
### Run 7

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
JJ_STORE_DOC_REFERENCE=target/debug/examples/docs_reference pnpm docs:generate
pnpm docs:check
```

**Notes**

The already completed documentation helper regenerated the canonical CLI
reference without weakening the managed Cargo storage diagnostic. The remote
documentation gate then rendered 9 Mermaid diagrams offline and validated 145
files, generated references, links and anchors.
<!-- /run -->

<!-- run -->
### Run 8

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
pnpm exec spec-validator doctor --json
pnpm spec:search "hosted image"
pnpm spec:validate --only governance,summary,fileLimits,verification
pnpm exec spec-validator validate --json
```

**Notes**

Spec Validator 0.2.1 is the current registry release. Doctor passes with QMD
native indexing available and one non-failing warning for repository-owned
script aliases; QMD returns the hosted-image requirement and milestone. After
the hosted topics were split at the CI-reported 400-line boundary, the focused
four-validator gate accepts 4,778 chapters and 213 requirements with no findings.
<!-- /run -->

<!-- run -->
### Run 9

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
pnpm check:progress
```

**Notes**

The first closure run correctly rejected a normalized JavaScript test name, a
Python script without a named function, the missing M8a.12 evidence link and
four changed documentation/configuration paths omitted from the fresh evidence
file list. This record repairs those ledger references without changing the
product or completion status.
<!-- /run -->

<!-- run -->
### Run 10

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
pnpm check:progress
```

**Notes**

The repaired ledger passes with 190 tasks and 1,098 evidence records. M8a.12
remains In progress and is now linked to this pending evidence; native arm64
publication acceptance remains the sole closing gate.
<!-- /run -->

<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Run the native arm64 main-image publication lane and its container acceptance.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

jj-store 0.2.0; Rust 1.99.0; Debian 12 Bookworm; configuration format 2;
embedded RustFS 1.0.1; HTTP protocol 1; amd64 candidate image index
`sha256:d2e79a5d06a049ca280cbe0b0c9b74f3807d33008382ac96c405d123333b303e`.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Configuration format 2 and existing HTTP/session formats are unchanged. The
image payload adds the paired `jj-store-rustfs` executable, an owner-writable
`/data` seed, port 8080 and the `serve-hosted` default command. Hosted
initialization writes the existing installation, policy, catalog, storage-owner
and embedded-RustFS credential formats atomically under `/data/jj-store`.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

`jj-store init --hosted` creates one private authenticated installation with
embedded RustFS, an HTTPS public origin and a plaintext reverse-proxy backend.
`jj-store serve-hosted` initializes once from environment input and thereafter
opens the complete retained installation without requiring the bootstrap token.
The distroless non-root image keeps its root filesystem read-only compatible,
stores all authority on one `/data` volume, serves the bundled UI/Help, and
contains the exact paired RustFS helper. LocalTrusted and explicit `server run`
behavior remain available and unchanged.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Push the source-bound image slice, let the native amd64 and arm64 publication
runners execute the same container acceptance, then close M8a.12 on the exact
published head before beginning the separately governed R2 backup slice.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-COMPAT-005 now admits the first-party hosted Linux image with paired embedded RustFS, private proxy HTTP, one persistent volume and cold restart while retaining separate external-provider, backup/restore and migration gates.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: updated
reason: M8a.12 has passing amd64 image acceptance and an implemented native arm64 acceptance lane, but remains In progress until that hosted lane passes on the published source head. M8a remains Deferred for its independent backup and wider shared-platform children.

```
<!-- /evidence-field -->
