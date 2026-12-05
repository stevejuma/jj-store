# GB1 storage gate

The bridge root selects immutable Git object and representation records through
the existing radix catalog. Raw bodies use the native streamed file codec;
record validation checks OID/profile/closure and publication retains the
complete native dependency set. Missing or changed records fail cold recovery
and copy. No accepted state relies on a cache-local extra table. Code
repositories carry manifest-selected Git facts through the qualified data-only
origin reducer. WorkStore homes keep their existing origin freeze.

Default conversion admits at most 100,000 retained records, three GiB of
aggregate raw Git object bytes, 32 MiB for any one object and dependency or
ancestry depth 512. The aggregate counter is invocation-owned rather than a
retained-memory allowance. Exhaustion rejects the complete closure, and neither
repository content nor remote configuration can weaken these bounds.
