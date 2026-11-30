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

## Add verified R2 restore points

Authenticate Wrangler and create a private bucket:

```sh
pnpm dlx wrangler whoami
pnpm dlx wrangler r2 bucket create jj-store-backup
pnpm dlx wrangler r2 bucket list
```

Create a bucket-scoped **Object Read & Write** R2 API token for that bucket in
Cloudflare. Add its S3 credentials to Coolify as `JJ_STORE_BACKUP_ACCESS_KEY`
and `JJ_STORE_BACKUP_SECRET_KEY`, then configure:

```text
JJ_STORE_BACKUP_ENDPOINT=https://ACCOUNT_ID.r2.cloudflarestorage.com
JJ_STORE_BACKUP_BUCKET=jj-store-backup
JJ_STORE_BACKUP_REGION=auto
JJ_STORE_BACKUP_INTERVAL_SECONDS=3600
```

The process keeps this overlay in memory. It does not rewrite `server.toml`,
expose R2 to the browser or place R2 in the foreground request path. Every
registered repository is copied immediately and then periodically into a fresh
immutable restore-point namespace. The live bootstrap status represents the most
recently processed repository for each target.

For a recovery drill, stop the Coolify service and run:

```sh
docker compose run --rm jj-store backup restore \
  --config /data/jj-store/server.toml \
  --target r2 \
  --repo-id REPOSITORY_ID
```

The command requires the installation lock, verifies the selected point without
bucket listing, writes immutable objects first and the manifest last, and then
performs full native recovery before it reports success. Start the service only
after restore completes.

## Verify startup

The container readiness event reports `transport: reverse-proxy-http`. Open
`https://jj.ju.ma` and sign in with a repository token. A browser login
exchanges that bearer credential for a Secure, HttpOnly, SameSite=Strict
session, so a normal reload remains signed in. The operator token is for
repository creation, not routine browser login.

Use a qualified version tag or immutable image digest for production. Keep the
named volume backup even when the independently verified R2 restore-point worker
is enabled; the remote copy is a recovery path, not live primary storage.
