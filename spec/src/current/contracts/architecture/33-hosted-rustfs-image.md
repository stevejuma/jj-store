# Hosted RustFS image

The first-party hosted image includes the paired embedded RustFS executable and
owns one persistent installation root. Its default command atomically creates an
authenticated installation only when that root is empty, then reuses the exact
configuration, object volume and browser-session store on restart. RustFS stays
loopback-only and has no published port.

The image also includes target-native `lapis-acp` and the paired custom
`jj-store-jj`. Its default environment selects both as one first-party remote
agent runtime; a partial override fails before serving, and the process overlay
does not persist executable paths or definitions into `server.toml`. An empty
definition list is valid until a `manage-agents` operator explicitly shares an
agent. Rolling-main and qualified-release image workflows execute both helpers
from the candidate image; versioned native archives retain them for the same
target architecture.

The application listens on private HTTP only in the explicit reverse-proxy
profile. An external proxy owns public HTTPS, certificate renewal and redirects
without making forwarded headers an authority. Container publication requires
both linux/amd64 and linux/arm64 builds plus the numeric-non-root,
read-only-root, persistent-volume restart acceptance.

The image owns an exec-form healthcheck implemented by the bundled `jj-store`
binary, without a shell or auxiliary HTTP client. It loads the retained hosted
configuration, connects only to the listener's loopback address and supplies the
configured public Host and Origin plus the current protocol header. The bounded
probe succeeds only when the admitted bootstrap response reports the
authenticated profile and ready storage; it sends no credential and follows no
redirect. Image acceptance requires Docker to report healthy on both the first
initialization and the retained-volume cold restart.

The same installation volume owns private browser-session and passkey records.
Passkeys therefore survive image replacement without entering RustFS repository
objects or external backup authority. The image does not terminate TLS or
require HTTPS on its private listener: WebAuthn is enabled by the authenticated
public HTTPS origin supplied by the reverse proxy, while literal loopback
`http://localhost` remains an authenticated development-only origin.

An external verified backup remains a separate recovery authority and cannot
replace the local RustFS primary or its volume lifecycle.

The image accepts one optional all-or-nothing `JJ_STORE_BACKUP_*` environment
family and applies it only to the loaded process configuration. The mounted
`server.toml` stays unchanged, the browser never receives S3 configuration, and
an offline restore uses the same installation lock that excludes a running
server. Image publication remains independent from real-provider qualification.
