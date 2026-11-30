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

For production, replace `main` with a qualified version tag or immutable digest.
Do not expose RustFS: it is a child process bound to literal loopback inside the
container. Keep `read_only`, `/tmp` tmpfs, dropped capabilities and
`no-new-privileges` enabled.
