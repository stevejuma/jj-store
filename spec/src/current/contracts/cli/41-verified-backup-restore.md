# Verified backup configuration and offline restore

Format 2 admits at most sixteen uniquely named `wal-copy` backup targets. Each
target supplies an HTTPS S3 endpoint, bucket, region, bounded schedule and
credential reference. Credentials remain environment or OS references; secret
values are never serialized or returned. Loopback HTTP remains an explicit test
or local-development exception only.

`serve-hosted` MAY construct one target named `r2` from the fixed
`JJ_STORE_BACKUP_*` environment family. The overlay exists only in process
memory and never edits the installation-owned `server.toml`. A partial overlay,
an invalid interval or an attempted replacement of configured targets fails
before listening. The primary storage stanza remains embedded RustFS.

`jj-store backup restore --config PATH --target NAME --repo-id ID` is an offline
administrative operation. It must acquire the embedded-storage installation
lock, so a running server excludes restore. The command selects only a
configured target and resolves its credential reference from process memory. It
accepts no arbitrary object key, bucket, destination path or manifest bytes.

`jj-store backup create --config PATH --target NAME --repo-id ID` is the
matching offline capture operation for a configured native primary, including
the legacy external-S3 profile. It acquires the installation lock, binds one
read-only repository session, creates and reads back one immutable verified
restore point, and never starts a listener or mutates source authority. The
explicit repository and preconfigured target keep migration bounded;
filesystem-only storage is rejected.

The command restores `latest-verified`, verifies the complete native closure
through the service boundary, shuts embedded RustFS down cleanly and reports
repository, epoch, WAL position, complete head count, object count and byte
count. The create command reports the same fields plus whether its point
advanced `latest-verified`. JSON output additionally includes the complete
heads, manifest digest and immutable certificate key. Neither command starts the
HTTP listener. Explicit historical-certificate selection, online restore and
backup deletion remain deferred.
