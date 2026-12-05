---
schema: 1
id: E-M12-011
---

# E-M12-011

<!-- evidence-field:id markdown -->
## Id

E-M12-011
<!-- /evidence-field -->

<!-- evidence-field:tasks list -->
## Tasks

- M12
- M12.3
<!-- /evidence-field -->

<!-- evidence-field:requirements list -->
## Requirements

- JST-GIT-004
<!-- /evidence-field -->

<!-- evidence-field:date markdown -->
## Date

2026-12-05
<!-- /evidence-field -->

<!-- evidence-field:kind markdown -->
## Kind

native-git-large-closure-qualification
<!-- /evidence-field -->

<!-- evidence-field:revision markdown -->
## Revision

Enclosing Jujutsu change kozoyqys.
<!-- /evidence-field -->

<!-- evidence-field:before markdown -->
## Before

The installed CLI retained a fixed 256 MiB aggregate raw-object ceiling. The
live jj-store repository fetch ran for about 25 minutes and accepted no complete
remote update before returning `Git object byte limit`. The hosted repository
remained healthy and retained only the earlier partial operation.
<!-- /evidence-field -->

<!-- evidence-field:files list -->
## Files

- crates/jj-store-jj/src/git_bridge/mod.rs
- crates/jj-store-jj/tests/git_bridge_limits.rs
- spec/src/current/contracts/git-interop/06-gb1-storage-gate.md
- spec/src/current/contracts/jj-integration/19-exact-git-representation-conversion.md
- spec/src/current/progress/M12/history/M12/index.md
- spec/src/current/progress/M12/history/M12.3/index.md
- spec/src/history/2026/12/05/E-M12-011/index.md
<!-- /evidence-field -->

<!-- evidence-field:tests list -->
## Tests

- crates/jj-store-jj/tests/git_bridge_limits.rs#default_git_conversion_limits_cover_qualified_large_repository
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
git rev-list --objects 27143e592df58150e958efd9b5f0f6f17ce4f1c4 | git cat-file --batch-check
git ls-remote --heads --tags https://github.com/stevejuma/jj-store.git | git rev-list --objects --stdin | git cat-file --batch-check
```

**Notes**

Read-only measurement found 58,545 objects and 2,718,079,854 raw bytes on main.
All 58,610 objects reachable from current GitHub heads and tags total
2,718,298,484 raw bytes. The largest object is 7,619,702 bytes. Three GiB is the
smallest whole-GiB fixed ceiling above that qualified closure; 100,000 records,
32 MiB per object and depth 512 remain unchanged.
<!-- /run -->

<!-- run -->
### Run 2

```yaml
result: fail
failures: 1
hasNote: true
noteEncoding: markdown
```

```shell
pnpm dev:cargo -- test -p jj-store-jj --test git_bridge_limits default_git_conversion_limits_cover_qualified_large_repository -- --exact
```

**Notes**

The managed Cargo boundary refused local compilation before running the test:
4.5 GiB was free while repository policy requires 30 GiB. No protected state or
another agent's build target was removed. The exact regression remains assigned
to hosted CI.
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
cargo fmt --all -- --check
node scripts/check-progress.mjs
pnpm exec spec-validator first --base 27143e592df58150e958efd9b5f0f6f17ce4f1c4 --head <working-copy-commit> --json
pnpm exec spec-validator validate --json
pnpm exec prettier --check <changed Markdown files>
```

**Notes**

Rust formatting and changed Markdown formatting passed. Protected progress
passed across 192 tasks and 1,147 evidence records; spec-first mapped both
protected Rust files to both owning canonical chapters; all eight static
validators passed across 4,894 chapters and 213 requirements.
<!-- /run -->

<!-- /evidence-field -->

<!-- evidence-field:result markdown -->
## Result

pending
<!-- /evidence-field -->

<!-- evidence-field:remaining list -->
## Remaining

- Run the exact Rust regression and focused package checks in hosted CI.
- Publish a CLI containing the qualified bound before retrying the live fetch.
- Complete the live fetch and native publication receipt separately.
<!-- /evidence-field -->

<!-- evidence-field:versions markdown -->
## Versions

macOS ARM64; jj 0.47.1; Git 2.55.0; Rust 1.99.0; jj-store 0.4.0 source
27143e592df58150e958efd9b5f0f6f17ce4f1c4.
<!-- /evidence-field -->

<!-- evidence-field:formats markdown -->
## Formats

No native object, WAL, manifest, receipt, Git representation or HTTP format
change. The fixed aggregate raw-object admission bound changes from 256 MiB to
three GiB; per-object, record-count and dependency-depth limits are unchanged.
<!-- /evidence-field -->

<!-- evidence-field:scope markdown -->
## Scope

Permit a complete bounded native conversion of the current first-party
repository without adding repository-controlled configuration or weakening
individual-object, record-count or dependency-depth safety.
<!-- /evidence-field -->

<!-- evidence-field:next markdown -->
## Next

Pass hosted CI, release the CLI, retry the hosted repository fetch and record
the final durable native operation separately.
<!-- /evidence-field -->

<!-- evidence-field:contract_review yaml -->
## Contract review

```yaml
status: changed
reason: JST-GIT-004 still requires a complete bounded dependency closure; the
  owning conversion topic now records the qualified three-GiB aggregate bound
  and unchanged per-object, record and depth guards.
```
<!-- /evidence-field -->

<!-- evidence-field:milestone_review yaml -->
## Milestone review

```yaml
status: unchanged
reason: M12 and M12.3 remain Done for the qualified bookmark bridge. This is a
  bounded-capacity maintenance correction; CLI release and live large-repository
  publication remain explicit follow-up acceptance.
```
<!-- /evidence-field -->
