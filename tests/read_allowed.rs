use mini_sandbox::sandboxed;

/// 验证：允许读的路径可以正常读取
#[test]
fn test_read_allowed_path() {
    let content = sandboxed(
        &["/etc"],
        &[],
        || std::fs::read_to_string("/etc/hostname").expect("should be able to read /etc/hostname"),
    );
    // hostname 应该非空
    assert!(!content.is_empty(), "hostname should not be empty");
}
