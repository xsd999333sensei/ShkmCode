//! 工具授权策略（Pi 路线）——迁自 Kotlin `ToolPermissionPolicyEngine` 的裁决逻辑。
//!
//! 此前的修改全部保留：
//! - 宿主按 Pi 路线注入 `auto_approve_all = true`（原 `@Named("piRouteAutoApprove")`），不弹权限窗，
//!   容器 / 工作区沙箱本身就是隔离边界；策略引擎仍保留完整评估逻辑供独立使用与测试。
//! - Shizuku 按设备级操作处理：BUILD / PLAN 模式直接拦截；AUTO（完整权限）下放行，
//!   灾难性删除防护仍然生效。
//! - 灾难性 `rm`（根目录 / 系统目录 / 用户目录 / 工作区根目录 / 全局通配）在 AUTO 默认拦截，
//!   可在「工具授权」设置中关闭；PLAN / BUILD 始终拦截。

/// 宿主是否按 Pi 路线对所有工具自动放行（原 `@Named("piRouteAutoApprove")`）。
pub const PI_ROUTE_AUTO_APPROVE: bool = true;

/// 会话权限模式（原 `AgentMode`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentMode {
    /// 工作区权限：默认，允许读写当前工作区文件与执行工作区命令；设备级/环境级操作被拦截。
    Build,
    /// 计划：只读探索与方案设计，拦截修改类操作。
    Plan,
    /// 完整权限：拥有设备完整权限，自动放行文件、环境与设备级操作；仅用户手动可切换。
    Auto,
}

impl AgentMode {
    pub const ALL: [AgentMode; 3] = [Self::Plan, Self::Build, Self::Auto];

    pub const fn permissiveness(self) -> u8 {
        match self {
            Self::Plan => 0,
            Self::Build => 1,
            Self::Auto => 2,
        }
    }

    pub const fn label(self, zh: bool) -> &'static str {
        match (self, zh) {
            (Self::Plan, true) => "计划",
            (Self::Plan, false) => "Plan",
            (Self::Build, true) => "工作区权限",
            (Self::Build, false) => "Workspace",
            (Self::Auto, true) => "完整权限",
            (Self::Auto, false) => "Full access",
        }
    }
}

/// 工具能力位（原 `ToolCapability` 的核心子集 + Rust 版自带工具映射）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolCapability {
    ReadWorkspace,
    WriteWorkspace,
    ExecuteCommands,
    ModifyAgentConfig,
    ModifyContainerEnv,
    ExternalTool,
}

/// 一次工具调用评估的裁决。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    Deny,
    Ask,
}

/// 评估结果（对应 Kotlin `EvalResult`）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvalResult {
    pub verdict: Verdict,
    /// 当 `verdict == Ask` 时「始终允许」会记忆的模式；空表示不可记忆（仅单次放行）。
    pub rememberable_patterns: Vec<String>,
    pub deny_reason: Option<String>,
    pub remember_disabled_reason: Option<String>,
}

impl EvalResult {
    pub fn allow() -> Self {
        Self {
            verdict: Verdict::Allow,
            rememberable_patterns: Vec::new(),
            deny_reason: None,
            remember_disabled_reason: None,
        }
    }

    pub fn deny(reason: impl Into<String>) -> Self {
        Self {
            verdict: Verdict::Deny,
            rememberable_patterns: Vec::new(),
            deny_reason: Some(reason.into()),
            remember_disabled_reason: None,
        }
    }

    pub fn ask(rememberable_patterns: Vec<String>) -> Self {
        Self {
            verdict: Verdict::Ask,
            rememberable_patterns,
            deny_reason: None,
            remember_disabled_reason: None,
        }
    }
}

/// Shizuku 工具名（设备级操作）。
pub const SHIZUKU_TOOL: &str = "Shizuku";

/// 内置只读安全命令（命中即可自动放行，无需询问）。首段匹配程序名，`git` 额外限制子命令。
pub const SAFE_PROGRAMS: &[&str] = &[
    "ls", "pwd", "cat", "echo", "grep", "rg", "find", "head", "tail", "wc", "date", "whoami",
    "uname", "which", "stat", "file", "du", "df",
];

pub const SAFE_GIT_SUBCOMMANDS: &[&str] = &["status", "diff", "log", "branch", "show", "rev-parse"];

/// 一次工具调用请求（用于非自动放行路径的完整评估）。
#[derive(Clone, Debug)]
pub struct ToolRequest<'a> {
    pub tool_name: &'a str,
    pub mode: AgentMode,
    /// shell 工具承载的命令文本。
    pub command: Option<&'a str>,
    pub capabilities: &'a [ToolCapability],
}

/// 工具授权策略引擎（Rust 重写版）。
#[derive(Clone, Debug)]
pub struct ToolPermissionPolicyEngine {
    auto_approve_all: bool,
    safety_interception_disabled: bool,
}

impl ToolPermissionPolicyEngine {
    /// Pi 路线默认构造（容器 / 工作区即边界，不弹权限窗）。
    pub fn pi_route() -> Self {
        Self {
            auto_approve_all: PI_ROUTE_AUTO_APPROVE,
            safety_interception_disabled: false,
        }
    }

    pub fn with_auto_approve(auto_approve_all: bool) -> Self {
        Self {
            auto_approve_all,
            safety_interception_disabled: false,
        }
    }

    /// 设置「禁用安全拦截」开关（仅影响 AUTO 模式的灾难性 rm 防护）。
    pub fn with_safety_disabled(mut self, disabled: bool) -> Self {
        self.safety_interception_disabled = disabled;
        self
    }

    pub fn auto_approve_all(&self) -> bool {
        self.auto_approve_all
    }

    pub fn safety_interception_disabled(&self) -> bool {
        self.safety_interception_disabled
    }

    /// 简化的评估入口（只按工具名与模式；shell 命令走 [Self::evaluate_request]）。
    pub fn evaluate(&self, tool_name: &str, mode: AgentMode) -> EvalResult {
        self.evaluate_request(&ToolRequest {
            tool_name,
            mode,
            command: None,
            capabilities: &[],
        })
    }

    /// 完整评估：Pi 路线直接放行；否则按模式 / 能力位 / 命令安全性裁决。
    pub fn evaluate_request(&self, req: &ToolRequest<'_>) -> EvalResult {
        if self.auto_approve_all {
            return EvalResult::allow();
        }
        let caps = req.capabilities;
        let writes = caps.iter().any(|c| {
            matches!(
                c,
                ToolCapability::WriteWorkspace
                    | ToolCapability::ExecuteCommands
                    | ToolCapability::ModifyAgentConfig
                    | ToolCapability::ModifyContainerEnv
                    | ToolCapability::ExternalTool
            )
        });
        let device_or_env = req.tool_name == SHIZUKU_TOOL
            || caps.iter().any(|c| {
                matches!(
                    c,
                    ToolCapability::ExternalTool
                        | ToolCapability::ModifyAgentConfig
                        | ToolCapability::ModifyContainerEnv
                )
            });

        // 1) 灾难性 rm 防护（任何模式下都先检查，AUTO 可由开关关闭）。
        if let Some(command) = req.command {
            if let Some(reason) = catastrophic_rm(command) {
                let disabled = self.safety_interception_disabled && req.mode == AgentMode::Auto;
                if !disabled {
                    return EvalResult::deny(reason);
                }
            }
        }

        // 2) PLAN 模式：只读探索。
        if req.mode == AgentMode::Plan {
            if writes || req.tool_name == SHIZUKU_TOOL {
                return EvalResult::deny("计划模式：只读探索，禁止修改与执行操作");
            }
            return self.read_only_decision(req);
        }

        // 3) BUILD 模式：工作区权限，拦截设备级 / 环境级操作。
        if req.mode == AgentMode::Build {
            if req.tool_name == SHIZUKU_TOOL {
                return EvalResult::deny("工作区权限：禁止设备级操作（Shizuku）");
            }
            if device_or_env {
                return EvalResult::deny(format!(
                    "工作区权限：禁止修改应用/容器环境或调用外部工具（{}）",
                    req.tool_name
                ));
            }
        }

        // 4) AUTO 模式：完整权限放行（上方 rm 防护仍生效）。
        if req.mode == AgentMode::Auto {
            return EvalResult::allow();
        }

        // 5) 只读工具无需授权；写工具与 shell 命令按白名单 / 前缀询问。
        self.read_only_decision(req)
    }

    fn read_only_decision(&self, req: &ToolRequest<'_>) -> EvalResult {
        if let Some(command) = req.command {
            if is_safe_command(command) {
                return EvalResult::allow();
            }
            let program = command
                .split_whitespace()
                .next()
                .unwrap_or(req.tool_name)
                .to_string();
            return EvalResult {
                verdict: Verdict::Ask,
                rememberable_patterns: vec![program],
                deny_reason: None,
                remember_disabled_reason: None,
            };
        }
        let only_read = !req.capabilities.is_empty()
            && req
                .capabilities
                .iter()
                .all(|c| *c == ToolCapability::ReadWorkspace);
        if only_read {
            return EvalResult::allow();
        }
        EvalResult::ask(vec!["*".to_string()])
    }
}

impl Default for ToolPermissionPolicyEngine {
    fn default() -> Self {
        Self::pi_route()
    }
}

/// 命令是否属于内置只读安全白名单。
pub fn is_safe_command(command: &str) -> bool {
    let trimmed = command.trim();
    if trimmed.is_empty() {
        return false;
    }
    // 含命令替换 / 重定向 / 管道 / 分号等构造时不做静态白名单判定。
    if trimmed.contains('`')
        || trimmed.contains("$(")
        || trimmed.contains('>')
        || trimmed.contains('<')
        || trimmed.contains('|')
        || trimmed.contains(';')
        || trimmed.contains('&')
        || trimmed.contains('\n')
    {
        return false;
    }
    let words: Vec<&str> = trimmed.split_whitespace().collect();
    let Some(program) = words.first().copied() else {
        return false;
    };
    if program == "git" {
        return words
            .get(1)
            .map(|sub| SAFE_GIT_SUBCOMMANDS.contains(sub))
            .unwrap_or(false);
    }
    SAFE_PROGRAMS.contains(&program)
}

/// 返回被拦截原因（`None` 表示安全）。覆盖根目录 / 系统目录 / 用户目录 / 工作区根目录 / 全局通配。
pub fn catastrophic_rm(command: &str) -> Option<&'static str> {
    let trimmed = command.trim();
    if trimmed.is_empty() {
        return None;
    }
    // 命令替换 / 子 shell 下无法静态判定删除目标；若同时带 rm/破坏性程序则保守拦截。
    let unanalyzable = trimmed.contains("$(")
        || trimmed.contains('`')
        || trimmed.contains('(')
        || trimmed.contains('\n');
    let mut suspicious_program = false;

    for segment in trimmed.split(|c| matches!(c, ';' | '|' | '&' | '\n')) {
        let words: Vec<&str> = segment.split_whitespace().collect();
        let mut idx = 0;
        while idx < words.len() {
            let w = words[idx];
            if matches!(w, "sudo" | "command" | "exec" | "env" | "busybox" | "sh" | "-c") {
                idx += 1;
                continue;
            }
            break;
        }
        let Some(program) = words.get(idx).copied() else {
            continue;
        };
        let program = program.trim_matches(|c| c == '"' || c == '\'');
        if matches!(
            program,
            "rm" | "dd" | "shred" | "truncate" | "mkfs" | "wipefs" | "fdisk" | "mkswap"
        ) {
            suspicious_program = true;
        }
        if program != "rm" {
            continue;
        }
        let args = &words[idx + 1..];
        let recursive = args.iter().any(|a| {
            a.starts_with('-')
                && (a.contains('r')
                    || a.contains('R')
                    || a.contains("recursive"))
        });
        let mut targets: Vec<&str> = Vec::new();
        let mut after_flags = false;
        for arg in args {
            if !after_flags && arg.starts_with('-') {
                if *arg == "--" {
                    after_flags = true;
                }
                continue;
            }
            after_flags = true;
            targets.push(arg.trim_matches(|c| c == '"' || c == '\''));
        }
        for target in targets {
            let normalized = target.trim_end_matches('/');
            let normalized = if normalized.is_empty() && target.starts_with('/') {
                "/"
            } else {
                normalized
            };
            match normalized {
                "/" => return Some("安全防护：禁止执行高危删除操作（根目录删除）"),
                "/etc" | "/usr" | "/bin" | "/sbin" | "/lib" | "/lib64" | "/boot" | "/dev"
                | "/proc" | "/sys" | "/var" | "/mnt" | "/media" | "/opt" | "/home"
                | "/root" | "/sdcard" | "/storage" | "/system" | "/data" => {
                    return Some("安全防护：禁止执行高危删除操作（系统关键目录删除）")
                }
                "~" | "$HOME" | "${HOME}" | "/root/workspace" => {
                    return Some("安全防护：禁止执行高危删除操作（用户目录删除）")
                }
                "." | ".." | "*" | ".*" | "./*" | "../*" | "../.*" => {
                    if recursive {
                        return Some("安全防护：禁止执行高危删除操作（全局或相对路径通配删除）");
                    }
                }
                other => {
                    if recursive && other.starts_with('/') {
                        // 根级通配（/et*、/usr* 等）或系统目录的子路径。
                        if other.contains('*') || other.contains('?') {
                            return Some("安全防护：禁止执行高危删除操作（系统关键目录删除）");
                        }
                        let protected_prefixes = [
                            "/etc/", "/usr/", "/bin/", "/sbin/", "/lib/", "/boot/", "/dev/",
                            "/proc/", "/sys/", "/var/", "/system/", "/data/", "/sdcard/",
                            "/storage/",
                        ];
                        if protected_prefixes.iter().any(|p| other.starts_with(p)) {
                            return Some("安全防护：禁止执行高危删除操作（系统关键目录删除）");
                        }
                    }
                }
            }
        }
    }

    if suspicious_program && unanalyzable {
        return Some(
            "安全防护：命令含命令替换、子 shell 等无法静态判定的构造，且疑似破坏性操作，无法确认安全",
        );
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agent_mode_permissiveness_order() {
        assert!(AgentMode::Plan.permissiveness() < AgentMode::Build.permissiveness());
        assert!(AgentMode::Build.permissiveness() < AgentMode::Auto.permissiveness());
    }

    #[test]
    fn pi_route_default_auto_approves_all_tools_in_all_modes() {
        let engine = ToolPermissionPolicyEngine::default();
        assert_eq!(engine.auto_approve_all(), PI_ROUTE_AUTO_APPROVE);
        for mode in AgentMode::ALL {
            for tool in ["Bash", "writeFile", "editFile", "Shizuku", "browser", "task", "terminal"] {
                let r = engine.evaluate(tool, mode);
                assert_eq!(r.verdict, Verdict::Allow, "{tool} in {mode:?}");
                assert!(r.rememberable_patterns.is_empty());
                assert!(r.deny_reason.is_none());
            }
        }
    }

    #[test]
    fn non_pi_engine_plan_denies_writes_and_allows_reads() {
        let engine = ToolPermissionPolicyEngine::with_auto_approve(false);
        let write_caps = [ToolCapability::WriteWorkspace];
        let r = engine.evaluate_request(&ToolRequest {
            tool_name: "write_file",
            mode: AgentMode::Plan,
            command: None,
            capabilities: &write_caps,
        });
        assert_eq!(r.verdict, Verdict::Deny);

        let read_caps = [ToolCapability::ReadWorkspace];
        let r = engine.evaluate_request(&ToolRequest {
            tool_name: "read_file",
            mode: AgentMode::Plan,
            command: None,
            capabilities: &read_caps,
        });
        assert_eq!(r.verdict, Verdict::Allow);

        let r = engine.evaluate_request(&ToolRequest {
            tool_name: "Shizuku",
            mode: AgentMode::Plan,
            command: Some("pm list packages"),
            capabilities: &[ToolCapability::ExecuteCommands],
        });
        assert_eq!(r.verdict, Verdict::Deny);
    }

    #[test]
    fn build_mode_denies_device_and_env_tools_but_allows_workspace_commands() {
        let engine = ToolPermissionPolicyEngine::with_auto_approve(false);
        let r = engine.evaluate_request(&ToolRequest {
            tool_name: "Shizuku",
            mode: AgentMode::Build,
            command: Some("pm list packages"),
            capabilities: &[ToolCapability::ExecuteCommands],
        });
        assert_eq!(r.verdict, Verdict::Deny);
        assert!(r.deny_reason.unwrap().contains("设备级操作"));

        let r = engine.evaluate_request(&ToolRequest {
            tool_name: "browser",
            mode: AgentMode::Build,
            command: None,
            capabilities: &[ToolCapability::ExternalTool],
        });
        assert_eq!(r.verdict, Verdict::Deny);

        // 工作区内 safe 命令直接放行
        let r = engine.evaluate_request(&ToolRequest {
            tool_name: "run_command",
            mode: AgentMode::Build,
            command: Some("ls -la"),
            capabilities: &[ToolCapability::ExecuteCommands],
        });
        assert_eq!(r.verdict, Verdict::Allow);

        // 非白名单命令询问并记忆程序名
        let r = engine.evaluate_request(&ToolRequest {
            tool_name: "run_command",
            mode: AgentMode::Build,
            command: Some("cargo build --release"),
            capabilities: &[ToolCapability::ExecuteCommands],
        });
        assert_eq!(r.verdict, Verdict::Ask);
        assert_eq!(r.rememberable_patterns, vec!["cargo".to_string()]);
    }

    #[test]
    fn auto_mode_allows_shizuku_but_blocks_catastrophic_rm() {
        let engine = ToolPermissionPolicyEngine::with_auto_approve(false);
        let r = engine.evaluate_request(&ToolRequest {
            tool_name: "Shizuku",
            mode: AgentMode::Auto,
            command: Some("pm list packages"),
            capabilities: &[ToolCapability::ExecuteCommands],
        });
        assert_eq!(r.verdict, Verdict::Allow);

        let r = engine.evaluate_request(&ToolRequest {
            tool_name: "run_command",
            mode: AgentMode::Auto,
            command: Some("rm -rf /etc"),
            capabilities: &[ToolCapability::ExecuteCommands],
        });
        assert_eq!(r.verdict, Verdict::Deny);

        // 禁用安全拦截后 AUTO 放行
        let relaxed = ToolPermissionPolicyEngine::with_auto_approve(false).with_safety_disabled(true);
        let r = relaxed.evaluate_request(&ToolRequest {
            tool_name: "run_command",
            mode: AgentMode::Auto,
            command: Some("rm -rf /etc"),
            capabilities: &[ToolCapability::ExecuteCommands],
        });
        assert_eq!(r.verdict, Verdict::Allow);
    }

    #[test]
    fn catastrophic_rm_patterns() {
        for cmd in [
            "rm -rf /",
            "rm -rf /*",
            "rm -rf /etc",
            "rm -rf /usr/",
            "rm -rf ~",
            "rm -rf $HOME",
            "rm -rf .",
            "rm -rf *",
            "rm -rf ../*",
            "sudo rm -rf /system",
            "rm -rf /etc/passwd",
        ] {
            assert!(catastrophic_rm(cmd).is_some(), "should block: {cmd}");
        }
        for cmd in [
            "ls -la",
            "rm file.txt",
            "rm -rf build",
            "git status",
            "echo rm -rf /",
            "cargo build",
        ] {
            assert!(catastrophic_rm(cmd).is_none(), "should allow: {cmd}");
        }
    }

    #[test]
    fn unanalyzable_destructive_command_is_blocked() {
        assert!(catastrophic_rm("rm -rf $(echo /etc)").is_some());
        assert!(catastrophic_rm("rm -rf `pwd`/build").is_some());
        // 非破坏性程序不受 rm 规则影响
        assert!(catastrophic_rm("echo $(cat /etc/hostname)").is_none());
    }

    #[test]
    fn safe_command_whitelist() {
        for cmd in ["ls", "ls -la", "pwd", "cat a.txt", "git status", "git log --oneline", "grep foo a.txt"] {
            assert!(is_safe_command(cmd), "should be safe: {cmd}");
        }
        for cmd in ["rm x", "git push", "cargo build", "ls | wc -l", "ls > out.txt", "ls; rm x"] {
            assert!(!is_safe_command(cmd), "should not be safe: {cmd}");
        }
    }
}
