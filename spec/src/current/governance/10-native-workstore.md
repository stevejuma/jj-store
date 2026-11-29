# Native WorkStore

M11 owns native projects and tasks under projects.md. The boundary checker
registers `jj-store-work` as a neutral model-only layer, with WAL allowed to
depend on it. The Rust library remains `jj_work`. WorkStore persistence changes
also require publication.md; native copy and fail-closed replication require
explicit regression evidence.
