use sandbox_macro::sandboxed;

/// 验证 #[sandboxed] 过程宏能正确编译并执行隔离
#[sandboxed(read = ["/etc"], write = ["/tmp"])]
fn macro_test_inner() -> (String, Result<String, std::io::Error>) {
    let hostname = std::fs::read_to_string("/etc/hostname").unwrap();
    let blocked = std::fs::read_to_string("/root/.bashrc");
    (hostname, blocked)
}

#[test]
fn test_macro_sandbox_applies() {
    let (hostname, blocked) = macro_test_inner();
    assert!(!hostname.is_empty(), "should read allowed path");
    assert!(
        blocked.is_err(),
        "should block read on unauthorized path"
    );
}
