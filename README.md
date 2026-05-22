# mini-sandbox

A minimal Linux filesystem sandbox for Rust, built on [Landlock](https://landlock.io). Provides both a runtime API and a `#[sandboxed]` procedural macro for declarative sandboxing.

## Features

- **Runtime API** – `sandboxed(read_paths, write_paths, closure)` applies Landlock restrictions then executes your code.
- **Procedural macro** – `#[sandboxed(read = [...], write = [...])]` wraps any function with sandbox rules.
- **Lightweight** – only two runtime dependencies: `landlock` + `libc`.
- **Best-effort compatibility** – gracefully degrades on older kernels (reports `RestrictionStatus`).

## Requirements

- Linux kernel **5.13+** (Landlock LSM)
- Rust **1.70+**

## Quick Start

### Cargo.toml

```toml
[dependencies]
mini-sandbox = { path = ".." }
sandbox-macro = { path = "../sandbox-macro" }
```

### Runtime API

```rust
use mini_sandbox::sandboxed;

fn main() {
    sandboxed(&["/tmp"], &[], || {
        // Allowed: read /tmp
        let _ = std::fs::read_dir("/tmp");
        // Blocked: read /
        let _ = std::fs::read_dir("/"); // EPERM
    });
}
```

### Procedural Macro

```rust
use sandbox_macro::sandboxed;

#[sandboxed(read = ["/tmp"], write = ["/tmp/output.txt"])]
fn process() {
    std::fs::write("/tmp/output.txt", "hello").unwrap();
    // Any access outside /tmp is blocked.
}
```

## How it works

1. Sets `PR_SET_NO_NEW_PRIVS` (required by Landlock).
2. Builds a Landlock ruleset with `AccessFs::from_all(ABI::V5)`.
3. Adds path-beneath rules for `read` (`ReadFile | ReadDir`) and `write` (`from_all`).
4. Calls `restrict_self()` – the restrictions are **irreversible** for the current thread/process.
5. Executes the closure.

> ⚠️ **Important**: Landlock restrictions are process-level and cannot be undone. Each integration test lives in its own file so Cargo compiles it as a separate binary.

## Testing

```bash
cargo test
```

13 tests (5 unit + 8 integration) verify allow/deny rules for read, write, full lockdown, and macro usage.

## Project Structure

```
mini-sandbox/
├── Cargo.toml              # Root workspace
├── src/
│   ├── lib.rs              # Runtime: sandboxed(), apply_landlock(), RestrictionStatus
│   └── main.rs             # Demo binary
├── sandbox-macro/
│   └── src/lib.rs          # #[sandboxed] proc macro
└── tests/
    ├── full_lockdown.rs    # Empty rules = deny-all
    ├── read_allowed.rs
    ├── read_blocked.rs
    ├── write_allowed.rs
    ├── write_blocked.rs
    ├── macro_works.rs
    └── unified_block_rules.rs
```

## License

MIT
