use jj_store_jj::git_bridge::Limits;

#[test]
fn default_git_conversion_limits_cover_qualified_large_repository() {
    let limits = Limits::default();
    assert_eq!(limits.objects, 100_000);
    assert_eq!(limits.bytes, 3 * 1024 * 1024 * 1024);
    assert_eq!(limits.object_bytes, 32 * 1024 * 1024);
    assert_eq!(limits.depth, 512);
}
