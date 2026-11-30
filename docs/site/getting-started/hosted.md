# Coolify hosted server

The first-party hosted profile keeps RustFS beside jj-store as a loopback-only
child process and lets Coolify/Traefik own public HTTPS. It preserves the local
storage semantics while enabling authenticated browser, CLI and API access at
`https://jj.ju.ma`.

## Prepare the resource

Use `deploy/coolify/docker-compose.yml` as a Docker Compose resource. Generate a
new operator token once and store it in Coolify as the secret
`JJ_STORE_OPERATOR_TOKEN`:

```sh
docker run --rm ghcr.io/stevejuma/jj-store:main \
  --format=json token generate
```

Configure the service domain as `https://jj.ju.ma` and route it to container
port 8080. Do not configure an origin certificate inside the container. Keep the
application port private, preserve the public Host, and leave WebSocket upgrades
enabled. Coolify handles certificate issuance, renewal and redirects.

The Compose resource retains a named volume at `/data`, a read-only root
filesystem, a bounded `/tmp` tmpfs, no Linux capabilities and
`no-new-privileges`. The first start creates `/data/jj-store`; later starts
reuse the same installation, RustFS objects and encrypted browser sessions.
RustFS has no published port.

## Verify startup

The container readiness event reports `transport: reverse-proxy-http`. Open
`https://jj.ju.ma` and sign in with a repository token. A browser login
exchanges that bearer credential for a Secure, HttpOnly, SameSite=Strict
session, so a normal reload remains signed in. The operator token is for
repository creation, not routine browser login.

Use a qualified version tag or immutable image digest for production. Keep the
named volume backup even when the independently verified R2 restore-point worker
is enabled; the remote copy is a recovery path, not live primary storage.
