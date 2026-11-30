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

## Migrate an external-R2 primary

Do not repoint a legacy volume in place. Keep its immutable image, configuration
and volume available for rollback, and prepare a separate empty `/data` volume
for the RustFS-primary installation.

First stop the legacy service. Run the new image once against the stopped legacy
configuration with its existing primary credentials and the new backup target
environment. Pass secrets through the environment or Coolify secret store, not
as command arguments:

```sh
docker run --rm \
  --volume LEGACY_VOLUME:/var/lib/jj-store \
  --env JJ_STORE_S3_ACCESS_KEY \
  --env JJ_STORE_S3_SECRET_KEY \
  --env JJ_STORE_BACKUP_ENDPOINT \
  --env JJ_STORE_BACKUP_BUCKET \
  --env JJ_STORE_BACKUP_REGION \
  --env JJ_STORE_BACKUP_ACCESS_KEY \
  --env JJ_STORE_BACKUP_SECRET_KEY \
  IMAGE_DIGEST backup create \
  --config /var/lib/jj-store/server.toml \
  --target r2 \
  --repo-id REPOSITORY_ID
```

The command acquires the legacy installation lock, reads one manifest-selected
native closure and exits only after the immutable restore point is verified. It
does not start a listener or change source authority.

Initialize the fresh volume with the same public URL and operator token, restore
while it is still offline, then register the recovered identity and name:

```sh
docker run --rm --volume NEW_VOLUME:/data \
  --env JJ_STORE_OPERATOR_TOKEN IMAGE_DIGEST init --hosted \
  --state-dir /data/jj-store \
  --public-url https://jj.ju.ma/ \
  --web-root /usr/share/jj-store/web

docker run --rm --volume NEW_VOLUME:/data \
  --env JJ_STORE_BACKUP_ENDPOINT \
  --env JJ_STORE_BACKUP_BUCKET \
  --env JJ_STORE_BACKUP_REGION \
  --env JJ_STORE_BACKUP_ACCESS_KEY \
  --env JJ_STORE_BACKUP_SECRET_KEY \
  IMAGE_DIGEST backup restore \
  --config /data/jj-store/server.toml \
  --target r2 \
  --repo-id REPOSITORY_ID

docker run --rm --volume NEW_VOLUME:/data IMAGE_DIGEST repository register \
  --config /data/jj-store/server.toml \
  --repo-id REPOSITORY_ID \
  --name REPOSITORY_NAME
```

Only after all three commands succeed should Coolify route `https://jj.ju.ma` to
the new volume on port 8080. Leave the legacy volume detached and unchanged
until HTTPS, reload-persistent sessions, repository reads and an immediate
backup point pass acceptance. Rollback reattaches that volume to its pinned
legacy image; it never consumes the new RustFS volume.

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
