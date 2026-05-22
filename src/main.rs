use mini_sandbox::sandboxed;
use sandbox_macro::sandboxed;

#[sandboxed(read = ["/etc"], write = ["/tmp"])]
fn demo_safe_tool() -> &'static str {
    let hostname = std::fs::read_to_string("/etc/hostname").unwrap();
    println!("[OK] read /etc/hostname: {}", hostname.trim());

    std::fs::write("/tmp/mini_sandbox_macro.txt", "from macro").unwrap();
    println!("[OK] write /tmp/mini_sandbox_macro.txt");

    match std::fs::write("/etc/should_fail.txt", "nope") {
        Ok(_) => println!("[UNEXPECTED] wrote to /etc!"),
        Err(e) => println!("[BLOCKED] write /etc denied: {}", e),
    }

    match std::fs::read_to_string("/root/.bashrc") {
        Ok(_) => println!("[UNEXPECTED] read /root!"),
        Err(e) => println!("[BLOCKED] read /root denied: {}", e),
    }

    "success"
}

fn main() {
    println!("=== Step 1: #[sandboxed] 过程宏 ===\n");
    let result = demo_safe_tool();
    println!("\nResult: {}", result);
}
