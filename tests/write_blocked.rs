use mini_sandbox::sandboxed;

/// 验证：未授权的写操作被 Landlock 拒绝
#[test]
fn test_write_blocked_path() {
    let result = sandboxed(
        &["/etc"],
        &[], // 没有给任何写权限
        || std::fs::write("/tmp/should_fail.txt", "nope"),
    );

    assert!(
        result.is_err(),
        "writing to unauthorized path should fail"
    );

    let err = result.unwrap_err();
    let err_msg = format!("{}", err);
    assert!(
        err_msg.contains("Permission denied") || err_msg.contains("Operation not permitted"),
        "expected permission error, got: {}",
        err_msg
    );
}
