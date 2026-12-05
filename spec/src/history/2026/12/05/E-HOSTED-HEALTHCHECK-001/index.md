---
schema: 1
id: E-HOSTED-HEALTHCHECK-001
---

# E-HOSTED-HEALTHCHECK-001

<!-- evidence-field:id markdown -->
## Id

E-HOSTED-HEALTHCHECK-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M8a.12
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-COMPAT-003
- JST-COMPAT-005
- JST-CLI-004
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-05
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

verification
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- Dockerfile
- crates/jj-store-cli/src/lib.rs
- crates/jj-store-cli/src/server_commands.rs
- crates/jj-store-cli/src/server_healthcheck.rs
- deploy/coolify/README.md
- scripts/container-acceptance.py
- scripts/release.test.mjs
- spec/src/current/contracts/architecture/23-public-distribution.md
- spec/src/current/contracts/architecture/33-hosted-rustfs-image.md
- spec/src/current/contracts/cli/40-public-installation.md
- spec/src/current/contracts/compatibility/02-requirements.md
- spec/src/current/governance/06-verification-scope.md
- spec/src/current/progress/M8a/index.md
- spec/src/current/verification/cli.md
- spec/src/current/verification/compat.md
- spec/src/history/2026/12/05/E-HOSTED-HEALTHCHECK-001/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- scripts/release.test.mjs#container images retain the paired embedded RustFS runtime
- crates/jj-store-cli/src/server_healthcheck.rs#hosted_probe_requires_admitted_bootstrap_and_ready_storage
- scripts/container-acceptance.py#wait_healthy
<!-- /evidence-field -->

<!-- evidence-field:runs runs -->
## Validation

<!-- run -->
### Run 1

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
node --test --test-name-pattern='container images retain the paired embedded RustFS runtime' scripts/release.test.mjs
```

**Notes**

The exact release regression failed 0/1 before implementation because the
Dockerfile had no image-defined `HEALTHCHECK`.
<!-- /run -->

<!-- run -->
### Run 2

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
pnpm dev:cargo -- fmt --all -- --check
node --test --test-name-pattern='container images retain the paired embedded RustFS runtime' scripts/release.test.mjs
node --test scripts/release.test.mjs
python3 -m py_compile scripts/container-acceptance.py
pnpm exec spec-validator validate --json
```

**Notes**

Rust formatting passed. The exact Dockerfile regression passed 1/1, the full
release-tooling file passed 9/9, Python compiled the image acceptance harness,
and all eight static specification validators passed across 4,894 chapters and
213 requirements.
<!-- /run -->

<!-- run -->
### Run 3

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
pnpm dev:cargo -- test -p jj-store server_healthcheck::tests::hosted_probe_requires_admitted_bootstrap_and_ready_storage --locked -- --exact
```

**Notes**

The repository build-storage preflight stopped before compilation because the
system data volume had 0.8 GiB free against the required 30 GiB minimum. Its
managed dry run found no eligible idle build outputs. This is an execution
environment blocker, so the hosted focused Rust test and candidate-image
acceptance remain required before merge.
<!-- /run -->

<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Pass the focused Rust regression on the pushed source.
- Build the candidate image and pass healthy first-start and cold-restart acceptance.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

jj-store 0.4.0 on base 27143e592df58150e958efd9b5f0f6f17ce4f1c4;
Rust contract 1.99; Node 24.15.0; spec-validator 0.2.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Docker image healthcheck metadata and the existing bootstrap JSON version 1.
No repository, object, WAL, receipt, API or credential format changes.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Add a hidden bundled-binary health probe for the hosted image. It loads the
retained configuration, uses loopback transport with admitted public headers,
requires authenticated ready bootstrap state and bounds the response to 1 MiB.
Container acceptance checks exact image metadata and both cold-start health
transitions. Live Coolify deployment is outside this source slice.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Pass hosted Rust and candidate-image acceptance, then merge the exact green PR
head before publishing or deploying a replacement image.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-COMPAT-003, JST-COMPAT-005 and JST-CLI-004 now require the
  first-party image's credential-free bounded loopback readiness probe and
  healthy first-start plus cold-restart acceptance.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M8a.12 remains In progress until the exact linux/amd64 and linux/arm64
  candidate images pass cold persistent-volume acceptance; this source slice
  does not establish publication or live Coolify deployment.

```
<!-- /evidence-field -->

