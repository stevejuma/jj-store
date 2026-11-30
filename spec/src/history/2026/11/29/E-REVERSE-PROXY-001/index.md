---
schema: 1
id: E-REVERSE-PROXY-001
---

# E-REVERSE-PROXY-001

<!-- evidence-field:id markdown -->
## Id

E-REVERSE-PROXY-001
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M8a.11
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-SEC-004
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

- crates/jj-store-server/src/config/types.rs
- crates/jj-store-server/src/config.rs
- crates/jj-store-server/src/installation.rs
- crates/jj-store-server/src/config/format-2-example.toml
- crates/jj-store-server/tests/configuration.rs
- crates/jj-store-server/tests/fixtures/configuration.md
- crates/jj-store-http/src/browser_session/tests.rs
- crates/jj-store-cli/src/server_process.rs
- crates/jj-store-cli/tests/server_executable.rs
- docs/site/reference/configuration.md
- docs/site/reference/security.md
- docs/site/reference/transport.md
- docs/maintenance/coverage.json
- spec/src/current/contracts/security/02-requirements.md
- spec/src/current/progress/M8a/index.md
- spec/src/current/verification/sec.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-server/tests/configuration.rs#reverse_proxy_http_requires_https_authenticated_public_origin
- crates/jj-store-server/tests/configuration.rs#documentation_configuration_examples_use_production_validation
- crates/jj-store-http/src/browser_session/tests.rs#forwarded_headers_never_replace_the_configured_public_authority
- crates/jj-store-cli/tests/server_executable.rs#cold_reverse_proxy_http_preserves_public_authority_without_local_tls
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
CARGO_INCREMENTAL=0 pnpm dev:cargo -- test -p jj-store-server --test configuration reverse_proxy_http_requires_https_authenticated_public_origin --locked -- --exact
```

**Notes**

The format-2 parser and validator accept only the explicit authenticated
reverse-proxy combination: no application TLS, no insecure-loopback escape,
an HTTPS public origin and an authenticated access policy. The regression first
failed because `reverse_proxy` was not a recognized configuration key.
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
CARGO_INCREMENTAL=0 pnpm dev:cargo -- test -p jj-store-http --lib browser_session::tests::forwarded_headers_never_replace_the_configured_public_authority --locked -- --exact
```

**Notes**

Exact configured Host and Origin remain authoritative. Adversarial `Forwarded`
and `X-Forwarded-*` values cannot replace or repair the request authority.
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
CARGO_INCREMENTAL=0 pnpm dev:cargo -- test -p jj-store --test server_executable cold_reverse_proxy_http_preserves_public_authority_without_local_tls --locked -- --exact
```

**Notes**

The cold server executable reports `reverse-proxy-http`, serves plaintext only
on its configured backend listener, admits the preserved `jj.ju.ma` authority
and rejects an internal Host even when forwarding headers claim the public one.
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
CARGO_INCREMENTAL=0 pnpm dev:cargo -- test -p jj-store-server --test configuration documentation_configuration_examples_use_production_validation --locked -- --exact
```

**Notes**

The documented Coolify-style configuration parses through the production
validator with an external HTTPS origin, private HTTP application listener and
embedded RustFS on literal loopback.
<!-- /run -->

<!-- run -->
### Run 5

```yaml
result: pass
failures: 0
hasNote: true
noteEncoding: markdown
```

```shell
pnpm format:check
pnpm docs:check
pnpm exec spec-validator validate --json
pnpm check:progress
```

**Notes**

Formatting, the documentation closure, specification validation and the final
milestone/evidence graph pass after the focused regressions.
<!-- /run -->

<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pass
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

[]
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

jj-store 0.2.0; configuration format 2; readiness event version 1; HTTP
protocol 1; Rust 1.99.0; pnpm 10.32.1.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

Configuration format 2 adds the optional `reverse_proxy` boolean with a false
default. Readiness event version 1 adds `reverse-proxy-http` as a transport
value without changing the event schema. HTTP admission and bearer/session
formats are unchanged.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Authenticated servers may listen on HTTP behind an external TLS terminator only
when `reverse_proxy = true`, `public_url` is HTTPS, application TLS is absent and
`insecure_loopback` is false. Direct TLS and explicit LocalTrusted loopback HTTP
remain supported. Host and Origin are still matched against the configured
public authority; forwarding metadata is never authority. The proxy remains
responsible for certificate lifecycle, public Host preservation, WebSocket
upgrades and keeping the backend listener private.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Package the server and embedded RustFS for the Coolify deployment while retaining
this transport acceptance.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-SEC-004 now permits explicit authenticated reverse-proxy TLS termination while retaining exact public authority admission and the existing direct-TLS and LocalTrusted boundaries.

```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: updated
reason: M8a.11 has focused parser, HTTP admission, cold executable and documentation-example acceptance. M8a remains Deferred for its existing backup, packaging and platform children.

```
<!-- /evidence-field -->

