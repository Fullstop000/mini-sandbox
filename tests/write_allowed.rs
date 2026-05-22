use mini_sandbox::sandboxed;

/// 验证：允许写的路径可以正常写入
#[test]
fn test_write_allowed_path() {
    let test_file = "/tmp/mini_sandbox_write_allowed_test.txt";
    let content = "hello from write_allowed test";

    sandboxed(
        &[],
        &["/tmp"],
        || {
            std::fs::write(test_file, content).expect("should be able to write /tmp");
        },
    );

    let read_back = std::fs::read_to_string(test_file).expect("should read back");
    assert_eq!(read_back, content);
    let _ = std::fs::remove_file(test_file);
}
