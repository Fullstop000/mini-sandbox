use mini_sandbox::sandboxed;

/// 统一测试：验证 sandbox 的所有允许/拒绝规则同时生效
///
/// 在一个独立的测试进程中运行，避免 Landlock 限制叠加。
#[test]
fn test_unified_all_block_rules() {
    let tmpfile = "/tmp/mini_sandbox_unified_test.txt";
    let _ = std::fs::remove_file(tmpfile);

    let results = sandboxed(
        &["/etc"],     // 允许读
        &["/tmp"],     // 允许写
        || {
            // 1. ✅ 允许读：/etc
            let read_allowed = std::fs::read_to_string("/etc/hostname");
            assert!(
                read_allowed.is_ok(),
                "read from allowed path /etc should succeed: {:?}",
                read_allowed.err()
            );
            assert!(!read_allowed.unwrap().is_empty());

            // 2. ✅ 允许写：/tmp
            let write_allowed = std::fs::write(tmpfile, "unified test");
            assert!(
                write_allowed.is_ok(),
                "write to allowed path /tmp should succeed: {:?}",
                write_allowed.err()
            );

            // 3. ✅ 允许读回自己写的文件
            let read_back = std::fs::read_to_string(tmpfile);
            assert_eq!(read_back.unwrap(), "unified test");

            // 4. ❌ 拒绝读：未授权的 /root
            let read_blocked = std::fs::read_to_string("/root/.bashrc");
            match read_blocked {
                Ok(_) => panic!("read from unauthorized path /root should be blocked"),
                Err(e) => assert_eq!(
                    e.kind(),
                    std::io::ErrorKind::PermissionDenied,
                    "expected PermissionDenied, got {:?}",
                    e
                ),
            }

            // 5. ❌ 拒绝写：只读的 /etc
            let write_blocked = std::fs::write("/etc/should_fail.txt", "nope");
            match write_blocked {
                Ok(_) => panic!("write to read-only path /etc should be blocked"),
                Err(e) => assert_eq!(
                    e.kind(),
                    std::io::ErrorKind::PermissionDenied,
                    "expected PermissionDenied, got {:?}",
                    e
                ),
            }

            // 6. ❌ 拒绝写：完全未授权的 /var
            let write_blocked2 = std::fs::write("/var/should_fail.txt", "nope");
            match write_blocked2 {
                Ok(_) => panic!("write to unauthorized path /var should be blocked"),
                Err(e) => assert_eq!(
                    e.kind(),
                    std::io::ErrorKind::PermissionDenied,
                    "expected PermissionDenied, got {:?}",
                    e
                ),
            }

            // 7. ❌ 拒绝读：完全未授权的 /proc
            let read_blocked2 = std::fs::read_to_string("/proc/1/environ");
            match read_blocked2 {
                Ok(_) => panic!("read from unauthorized path /proc should be blocked"),
                Err(e) => assert_eq!(
                    e.kind(),
                    std::io::ErrorKind::PermissionDenied,
                    "expected PermissionDenied, got {:?}",
                    e
                ),
            }

            "all rules verified"
        },
    );

    println!("unified test result: {}", results);
    let _ = std::fs::remove_file(tmpfile);
}

/// 统一测试：验证 #[sandboxed] 宏的允许/拒绝规则
#[test]
fn test_unified_macro_block_rules() {
    use sandbox_macro::sandboxed;

    #[sandboxed(read = ["/etc"], write = ["/tmp"])]
    fn inner_test() -> (bool, bool, bool, bool) {
        let read_ok = std::fs::read_to_string("/etc/hostname").is_ok();
        let write_ok = std::fs::write("/tmp/macro_unified.txt", "x").is_ok();
        let read_blocked = std::fs::read_to_string("/root/.bashrc").is_err();
        let write_blocked = std::fs::write("/etc/fail.txt", "x").is_err();
        let _ = std::fs::remove_file("/tmp/macro_unified.txt");
        (read_ok, write_ok, read_blocked, write_blocked)
    }

    let (read_ok, write_ok, read_blocked, write_blocked) = inner_test();

    assert!(read_ok, "macro: read from /etc should succeed");
    assert!(write_ok, "macro: write to /tmp should succeed");
    assert!(read_blocked, "macro: read from /root should be blocked");
    assert!(write_blocked, "macro: write to /etc should be blocked");
}
