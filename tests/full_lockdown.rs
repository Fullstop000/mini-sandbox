use mini_sandbox::sandboxed;

/// 验证：不指定任何路径时，Landlock 默认拒绝所有文件系统访问
#[test]
fn test_empty_paths_denies_all_fs() {
    let write_result = sandboxed(&[], &[], || {
        std::fs::write("/tmp/should_fail.txt", "nope")
    });
    
    assert!(
        write_result.is_err(),
        "empty ruleset should deny all filesystem access"
    );
    
    let err = write_result.unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::PermissionDenied,
        "expected permission denied, got: {:?}", err);
}
