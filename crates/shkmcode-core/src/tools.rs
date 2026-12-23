//! 本地工作区工具（Rust 重写版的 Agent 工具集）。
//!
//! 对应 Kotlin 版 `feature/agent/domain/tool/*` 的能力子集：工作区文件读写与编辑、搜索、
//! 列目录与命令执行。Pi 路线下工具调用由宿主自动放行（见 [`crate::permission`]），
//! 隔离边界是工作区沙箱目录（默认 `files/workspace`）与 Android 应用进程沙箱。

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};

/// 发送给模型的工具声明。
#[derive(Clone, Debug)]
pub struct ToolSpec {
    pub name: &'static str,
    pub description: &'static str,
    pub parameters: Value,
}

/// 内置工具声明（OpenAI function schema 形制，Anthropic / Gemini 复用 `parameters`）。
pub fn tool_specs() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            name: "list_files",
            description: "列出工作区内的文件与目录（相对工作区根）。",
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "相对工作区根的目录，默认根目录" }
                }
            }),
        },
        ToolSpec {
            name: "read_file",
            description: "读取工作区内的文本文件。",
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "相对工作区根的文件路径" }
                },
                "required": ["path"]
            }),
        },
        ToolSpec {
            name: "write_file",
            description: "创建或覆盖工作区内的文件（自动创建父目录）。",
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string" },
                    "content": { "type": "string" }
                },
                "required": ["path", "content"]
            }),
        },
        ToolSpec {
            name: "edit_file",
            description: "把工作区内文件的 old_text 首次出现替换为 new_text。",
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string" },
                    "old_text": { "type": "string" },
                    "new_text": { "type": "string" }
                },
                "required": ["path", "old_text", "new_text"]
            }),
        },
        ToolSpec {
            name: "search_code",
            description: "在工作区文本文件中按关键词搜索（不区分大小写），返回 path:line: 文本。",
            parameters: json!({
                "type": "object",
                "properties": {
                    "pattern": { "type": "string" },
                    "path": { "type": "string", "description": "相对工作区根的子目录，默认根目录" }
                },
                "required": ["pattern"]
            }),
        },
        ToolSpec {
            name: "run_command",
            description: "在工作区目录下用 sh -c 执行命令并返回退出码、stdout 与 stderr。",
            parameters: json!({
                "type": "object",
                "properties": {
                    "command": { "type": "string" }
                },
                "required": ["command"]
            }),
        },
    ]
}

/// 工作区沙箱：所有文件工具都限制在 root 之内。
#[derive(Clone, Debug)]
pub struct Workspace {
    root: PathBuf,
}

const MAX_READ_BYTES: u64 = 256 * 1024;
const MAX_WRITE_BYTES: usize = 1024 * 1024;
const MAX_OUTPUT_BYTES: usize = 16 * 1024;
const MAX_SEARCH_MATCHES: usize = 100;

impl Workspace {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        let _ = fs::create_dir_all(&root);
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// 把相对路径解析到工作区内；拒绝绝对路径、`..` 与符号链接逃逸。
    pub fn resolve(&self, rel: &str) -> Result<PathBuf, String> {
        let rel = rel.trim().trim_start_matches("./");
        if rel.is_empty() || rel == "." {
            return Ok(self.root.clone());
        }
        let rel_path = Path::new(rel);
        let mut clean = PathBuf::new();
        for comp in rel_path.components() {
            match comp {
                Component::Normal(part) => clean.push(part),
                Component::CurDir => {}
                Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                    return Err(format!("路径越出工作区：{rel}"));
                }
            }
        }
        let root_canon = fs::canonicalize(&self.root).unwrap_or_else(|_| self.root.clone());
        let candidate = root_canon.join(&clean);
        // 对已存在路径做真实路径校验，防止工作区内符号链接指向外部。
        if let Ok(existing) = fs::canonicalize(&candidate) {
            if !existing.starts_with(&root_canon) {
                return Err(format!("路径经符号链接越出工作区：{rel}"));
            }
            return Ok(existing);
        }
        // 不存在：检查最近的已存在祖先。
        let mut probe = candidate.parent();
        while let Some(p) = probe {
            if p.exists() {
                let p_canon = fs::canonicalize(p).map_err(|e| e.to_string())?;
                if !p_canon.starts_with(&root_canon) {
                    return Err(format!("路径越出工作区：{rel}"));
                }
                break;
            }
            probe = p.parent();
        }
        Ok(candidate)
    }

    pub fn list_files(&self, rel: &str) -> Result<String, String> {
        let dir = self.resolve(rel)?;
        let mut entries: Vec<_> = fs::read_dir(&dir)
            .map_err(|e| format!("无法读取目录：{e}"))?
            .filter_map(|e| e.ok())
            .collect();
        entries.sort_by_key(|e| e.file_name());
        let mut out = String::new();
        for entry in entries.into_iter().take(300) {
            let name = entry.file_name().to_string_lossy().to_string();
            let meta = entry.metadata().ok();
            match meta {
                Some(m) if m.is_dir() => out.push_str(&format!("d  {name}/\n")),
                Some(m) => out.push_str(&format!("f  {name}  ({} B)\n", m.len())),
                None => out.push_str(&format!("?  {name}\n")),
            }
        }
        if out.is_empty() {
            out.push_str("（空目录）\n");
        }
        Ok(out)
    }

    pub fn read_file(&self, rel: &str) -> Result<String, String> {
        let path = self.resolve(rel)?;
        let meta = fs::metadata(&path).map_err(|e| format!("无法读取 {rel}：{e}"))?;
        if meta.is_dir() {
            return Err(format!("{rel} 是目录，不能按文件读取"));
        }
        if meta.len() > MAX_READ_BYTES {
            return Err(format!(
                "{rel} 过大（{} 字节，上限 {MAX_READ_BYTES} 字节）",
                meta.len()
            ));
        }
        fs::read_to_string(&path).map_err(|e| format!("无法按文本读取 {rel}：{e}"))
    }

    pub fn write_file(&self, rel: &str, content: &str) -> Result<String, String> {
        if content.len() > MAX_WRITE_BYTES {
            return Err(format!("内容过大（上限 {MAX_WRITE_BYTES} 字节）"));
        }
        let path = self.resolve(rel)?;
        if path == fs::canonicalize(&self.root).unwrap_or_else(|_| self.root.clone()) {
            return Err("不能把工作区根目录当文件写入".to_string());
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("无法创建目录：{e}"))?;
        }
        fs::write(&path, content).map_err(|e| format!("写入失败：{e}"))?;
        Ok(format!("已写入 {} 字节到 {rel}", content.len()))
    }

    pub fn edit_file(&self, rel: &str, old_text: &str, new_text: &str) -> Result<String, String> {
        if old_text.is_empty() {
            return Err("old_text 不能为空".to_string());
        }
        let path = self.resolve(rel)?;
        let content = fs::read_to_string(&path).map_err(|e| format!("无法读取 {rel}：{e}"))?;
        let Some(pos) = content.find(old_text) else {
            return Err(format!("在 {rel} 中没有找到 old_text"));
        };
        let mut updated = String::with_capacity(content.len() + new_text.len());
        updated.push_str(&content[..pos]);
        updated.push_str(new_text);
        updated.push_str(&content[pos + old_text.len()..]);
        fs::write(&path, &updated).map_err(|e| format!("写入失败：{e}"))?;
        Ok(format!("已更新 {rel}（{} 处替换）", 1))
    }

    pub fn search_code(&self, pattern: &str, rel: &str) -> Result<String, String> {
        let needle = pattern.trim();
        if needle.is_empty() {
            return Err("pattern 不能为空".to_string());
        }
        let needle_lower = needle.to_lowercase();
        let start = self.resolve(rel)?;
        let mut matches = Vec::new();
        walk_files(&start, 0, &mut |path| {
            if matches.len() >= MAX_SEARCH_MATCHES {
                return;
            }
            let Ok(meta) = fs::metadata(path) else {
                return;
            };
            if meta.len() > 512 * 1024 {
                return;
            }
            let Ok(text) = fs::read_to_string(path) else {
                return;
            };
            let rel_path = path
                .strip_prefix(self.root())
                .unwrap_or(path)
                .to_string_lossy()
                .replace('\\', "/");
            for (i, line) in text.lines().enumerate() {
                if matches.len() >= MAX_SEARCH_MATCHES {
                    break;
                }
                if line.to_lowercase().contains(&needle_lower) {
                    let snippet: String = line.chars().take(200).collect();
                    matches.push(format!("{rel_path}:{}: {}", i + 1, snippet.trim()));
                }
            }
        });
        if matches.is_empty() {
            Ok("（没有匹配）".to_string())
        } else {
            Ok(matches.join("\n"))
        }
    }

    /// 在工作区目录执行 shell 命令（Android 用 `/system/bin/sh`）。
    pub fn run_command(&self, command: &str) -> Result<String, String> {
        if command.trim().is_empty() {
            return Err("command 不能为空".to_string());
        }
        let _ = fs::create_dir_all(&self.root);
        let shell = if cfg!(target_os = "android") {
            "/system/bin/sh"
        } else {
            "sh"
        };
        let output = Command::new(shell)
            .arg("-c")
            .arg(command)
            .current_dir(&self.root)
            .output()
            .map_err(|e| format!("命令启动失败：{e}"))?;
        let mut out = String::new();
        out.push_str(&format!("exit code: {}\n", output.status.code().unwrap_or(-1)));
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        out.push_str("--- stdout ---\n");
        push_truncated(&mut out, &stdout);
        out.push_str("\n--- stderr ---\n");
        push_truncated(&mut out, &stderr);
        Ok(out)
    }

    /// 按工具名执行并返回 (输出文本, 是否失败)。
    pub fn execute(&self, name: &str, arguments: &str) -> (String, bool) {
        let args: Value = if arguments.trim().is_empty() {
            json!({})
        } else {
            match serde_json::from_str(arguments) {
                Ok(v) => v,
                Err(e) => return (format!("工具参数不是合法 JSON：{e}"), true),
            }
        };
        let str_arg = |key: &str| -> Result<String, String> {
            args.get(key)
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .ok_or_else(|| format!("缺少参数 {key}"))
        };
        let optional = |key: &str| -> String {
            args.get(key)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        };
        let result = match name {
            "list_files" => self.list_files(&optional("path")),
            "read_file" => str_arg("path").and_then(|p| self.read_file(&p)),
            "write_file" => str_arg("path").and_then(|p| str_arg("content").map(|c| (p, c))).and_then(|(p, c)| self.write_file(&p, &c)),
            "edit_file" => str_arg("path")
                .and_then(|p| str_arg("old_text").map(|o| (p, o)))
                .and_then(|(p, o)| str_arg("new_text").map(|n| (p, o, n)))
                .and_then(|(p, o, n)| self.edit_file(&p, &o, &n)),
            "search_code" => str_arg("pattern").and_then(|pat| self.search_code(&pat, &optional("path"))),
            "run_command" => str_arg("command").and_then(|c| self.run_command(&c)),
            other => Err(format!("未知工具：{other}")),
        };
        match result {
            Ok(text) => (text, false),
            Err(err) => (format!("错误：{err}"), true),
        }
    }
}

fn push_truncated(out: &mut String, text: &str) {
    if text.len() <= MAX_OUTPUT_BYTES {
        out.push_str(text);
    } else {
        let mut end = MAX_OUTPUT_BYTES;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        out.push_str(&text[..end]);
        out.push_str("\n…（输出已截断）");
    }
}

fn walk_files(dir: &Path, depth: usize, visit: &mut impl FnMut(&Path)) {
    if depth > 6 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.filter_map(|e| e.ok()).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().to_string();
        if name == ".git" || name == "node_modules" || name == "target" {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            walk_files(&path, depth + 1, visit);
        } else {
            visit(&path);
        }
    }
}

/// 删除目录树（编辑器删除文件用；不跟随符号链接）。
pub fn remove_path(path: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() || meta.is_file() {
        fs::remove_file(path)
    } else {
        fs::remove_dir_all(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_ws(tag: &str) -> Workspace {
        let dir = std::env::temp_dir().join(format!(
            "shkm-tools-{tag}-{}-{}",
            std::process::id(),
            crate::session::unix_now()
        ));
        let _ = fs::remove_dir_all(&dir);
        Workspace::new(dir)
    }

    #[test]
    fn tool_specs_have_required_schema() {
        let specs = tool_specs();
        assert_eq!(specs.len(), 6);
        for spec in &specs {
            assert!(!spec.description.is_empty());
            assert_eq!(spec.parameters["type"], "object");
        }
        assert!(specs.iter().any(|s| s.name == "edit_file"));
    }

    #[test]
    fn resolve_rejects_escape() {
        let ws = temp_ws("resolve");
        assert!(ws.resolve("../etc/passwd").is_err());
        assert!(ws.resolve("/etc/passwd").is_err());
        assert!(ws.resolve("a/../../b").is_err());
        assert!(ws.resolve("a/b.txt").is_ok());
        assert_eq!(ws.resolve(".").unwrap(), ws.root().to_path_buf());
    }

    #[test]
    fn write_read_edit_roundtrip() {
        let ws = temp_ws("rw");
        let (msg, err) = ws.execute("write_file", r#"{"path":"src/main.rs","content":"fn main() { println!(\"hi\"); }\n"}"#);
        assert!(!err, "{msg}");
        let (text, err) = ws.execute("read_file", r#"{"path":"src/main.rs"}"#);
        assert!(!err);
        assert!(text.contains("println"));
        let (msg, err) = ws.execute(
            "edit_file",
            r#"{"path":"src/main.rs","old_text":"hi","new_text":"hello"}"#,
        );
        assert!(!err, "{msg}");
        let (text, _) = ws.execute("read_file", r#"{"path":"src/main.rs"}"#);
        assert!(text.contains("hello") && !text.contains("hi\""));
    }

    #[test]
    fn edit_missing_text_is_error() {
        let ws = temp_ws("edit-miss");
        ws.write_file("a.txt", "abc").unwrap();
        let (_msg, err) = ws.execute("edit_file", r#"{"path":"a.txt","old_text":"zzz","new_text":"y"}"#);
        assert!(err);
    }

    #[test]
    fn list_and_search() {
        let ws = temp_ws("list");
        ws.write_file("a.txt", "hello world\nsecond line\n").unwrap();
        ws.write_file("sub/b.txt", "Hello Rust\n").unwrap();
        let list = ws.list_files("").unwrap();
        assert!(list.contains("a.txt"));
        assert!(list.contains("sub/"));
        let found = ws.search_code("hello", "").unwrap();
        assert!(found.contains("a.txt:1"));
        assert!(found.contains("sub/b.txt:1"));
    }

    #[test]
    fn unknown_tool_and_bad_json() {
        let ws = temp_ws("bad");
        let (msg, err) = ws.execute("nope", "{}");
        assert!(err && msg.contains("未知工具"));
        let (msg, err) = ws.execute("read_file", "not json");
        assert!(err && msg.contains("JSON"));
    }

    #[test]
    fn run_command_echo() {
        let ws = temp_ws("cmd");
        let (out, err) = ws.execute("run_command", r#"{"command":"echo shkm-ok"}"#);
        assert!(!err, "{out}");
        assert!(out.contains("exit code: 0"));
        assert!(out.contains("shkm-ok"));
    }
}
