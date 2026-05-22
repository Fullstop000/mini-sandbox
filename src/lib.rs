use landlock::{
    ABI, Access, AccessFs, CompatLevel, Compatible, Ruleset, RulesetAttr,
    RulesetCreatedAttr, RulesetStatus, path_beneath_rules,
};
use libc::{prctl, PR_SET_NO_NEW_PRIVS};

/// 进入 sandbox：限制文件系统访问，然后执行闭包
pub fn sandboxed<T>(
    read_paths: &[&str],
    write_paths: &[&str],
    f: impl FnOnce() -> T,
) -> T {
    apply_landlock(read_paths, write_paths).expect("sandbox setup failed");
    f()
}

/// 应用 Landlock 文件系统限制。
/// 
/// 注意：Landlock 限制是进程级且不可撤销的，
/// 调用后当前进程及所有子进程都会继承这些限制。
pub fn apply_landlock(
    reads: &[&str],
    writes: &[&str],
) -> Result<RestrictionStatus, Box<dyn std::error::Error>> {
    let ret = unsafe { prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) };
    if ret != 0 {
        return Err("PR_SET_NO_NEW_PRIVS failed".into());
    }

    let abi = ABI::V5;
    let ruleset = Ruleset::default()
        .set_compatibility(CompatLevel::BestEffort)
        .handle_access(AccessFs::from_all(abi))?
        .create()?;

    let ruleset = if !reads.is_empty() {
        ruleset.add_rules(path_beneath_rules(reads, AccessFs::ReadFile | AccessFs::ReadDir))?
    } else {
        ruleset
    };

    let ruleset = if !writes.is_empty() {
        ruleset.add_rules(path_beneath_rules(writes, AccessFs::from_all(abi)))?
    } else {
        ruleset
    };

    let status = ruleset.restrict_self()?;
    Ok(RestrictionStatus {
        ruleset: status.ruleset,
        no_new_privs: status.no_new_privs,
    })
}

/// Landlock 限制应用后的状态报告
#[derive(Debug, PartialEq, Eq)]
pub struct RestrictionStatus {
    pub ruleset: RulesetStatus,
    pub no_new_privs: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// sandboxed() 应该正确传递闭包的返回值
    #[test]
    fn test_closure_return_value() {
        let result = sandboxed(&[], &[], || 42);
        assert_eq!(result, 42);
    }

    /// sandboxed() 应该正确传递复杂返回值
    #[test]
    fn test_closure_return_string() {
        let result = sandboxed(&[], &[], || "hello from sandbox".to_string());
        assert_eq!(result, "hello from sandbox");
    }

    /// sandboxed() 应该允许闭包内 panic（正常传播）
    #[test]
    #[should_panic(expected = "test panic")]
    fn test_closure_panic_propagation() {
        sandboxed(&[], &[], || panic!("test panic"));
    }

    /// 验证 apply_landlock 返回正确的状态结构
    #[test]
    fn test_apply_landlock_returns_status() {
        let status = apply_landlock(&[], &[]).expect("apply_landlock should succeed");
        assert!(status.no_new_privs);
        assert_ne!(status.ruleset, RulesetStatus::NotEnforced,
            "Landlock should be supported on this kernel");
    }

    /// 验证 apply_landlock 可以接受真实路径
    #[test]
    fn test_apply_landlock_with_real_paths() {
        let status = apply_landlock(&["/etc"], &["/tmp"])
            .expect("apply_landlock with real paths should succeed");
        assert!(status.no_new_privs);
    }
}
