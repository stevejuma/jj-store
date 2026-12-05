# Coolify deployment

Deploy `docker-compose.yml` as a Coolify Docker Compose resource. Configure the
service domain as `https://jj.ju.ma`, select container port `8080`, and keep the
application port private. Coolify/Traefik owns certificate issuance, renewal,
HTTP-to-HTTPS redirection, public Host preservation and WebSocket upgrades. The
container intentionally serves ordinary HTTP and does not need an origin
certificate or a `[tls]` block.

Create one operator token before the first deployment and store it as the
Coolify secret `JJ_STORE_OPERATOR_TOKEN`:

```sh
docker run --rm ghcr.io/stevejuma/jj-store:main \
  --format=json token generate
```

The first start atomically creates `/data/jj-store/server.toml`, an
authenticated registry, an operator verifier and installation-owned RustFS
state. The plaintext operator credential is never written to the volume. Later
starts reuse the same state, browser sessions and RustFS data. Back up the named
`jj_store_data` volume; the separately configured verified R2 backup is an
additional recovery path, not a replacement for this persistent volume.

The image healthcheck loads that retained configuration and probes the private
listener over loopback. Coolify should use the image-defined healthcheck; no
custom `curl`, public HTTPS probe or container-side certificate is required.

Create the private backup bucket with the current Cloudflare CLI:

```sh
pnpm dlx wrangler whoami
pnpm dlx wrangler r2 bucket create jj-store-backup
pnpm dlx wrangler r2 bucket list
```

Create a bucket-scoped **Object Read & Write** R2 API token for
`jj-store-backup` in Cloudflare, then add these variables to the Coolify
resource. Wrangler can create and inspect buckets, but Cloudflare's long-lived
S3 access-key pair is issued through the R2 token flow rather than
`wrangler r2 bucket create`.

| Variable                           | Value                                              |
| ---------------------------------- | -------------------------------------------------- |
| `JJ_STORE_BACKUP_ENDPOINT`         | `https://ACCOUNT_ID.r2.cloudflarestorage.com`      |
| `JJ_STORE_BACKUP_BUCKET`           | `jj-store-backup`                                  |
| `JJ_STORE_BACKUP_REGION`           | `auto`                                             |
| `JJ_STORE_BACKUP_ACCESS_KEY`       | Token access-key ID; store as a Coolify secret     |
| `JJ_STORE_BACKUP_SECRET_KEY`       | Token secret access key; store as a Coolify secret |
| `JJ_STORE_BACKUP_INTERVAL_SECONDS` | `3600` by default; allowed range is 1–604800       |

The hosted process overlays this target in memory and never writes the R2
endpoint or credential references to `server.toml`. It backs up every registered
repository immediately at startup and then at the configured interval. The
bootstrap response reports bounded live progress; it never returns the bucket,
endpoint, object keys or credentials. Each target-level status reflects the most
recently processed repository.

Test restore only while the service is stopped. Keep the Coolify environment
available to the one-off command and use the repository ID shown by the app or
CLI:

```sh
docker compose stop jj-store
docker compose run --rm jj-store backup restore \
  --config /data/jj-store/server.toml \
  --target r2 \
  --repo-id REPOSITORY_ID
docker compose up -d jj-store
```

Restore reads the verified pointer, certificate and inventory without listing
the bucket, verifies every recorded object version/length/digest, installs the
manifest last and reopens the recovered repository through the service layer.
The installation lock prevents this command from running beside the server.

For production, replace `main` with a qualified version tag or immutable digest.
Do not expose RustFS: it is a child process bound to literal loopback inside the
container. Keep `read_only`, `/tmp` tmpfs, dropped capabilities and
`no-new-privileges` enabled.
