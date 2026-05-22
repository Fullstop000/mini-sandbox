use mini_sandbox::sandboxed;

/// 验证：未授权的读操作被 Landlock 拒绝
#[test]
fn test_read_blocked_path() {
    let result = sandboxed(
        &[], // 没有给任何读权限
        &[],
        || std::fs::read_to_string("/etc/hostname"),
    );

    assert!(
        result.is_err(),
        "reading from unauthorized path should fail"
    );

    let err = result.unwrap_err();
    let err_msg = format!("{}", err);
    assert!(
        err_msg.contains("Permission denied") || err_msg.contains("Operation not permitted"),
        "expected permission error, got: {}",
        err_msg
    );
}
