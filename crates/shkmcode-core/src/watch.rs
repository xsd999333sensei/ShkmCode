//! 文件变更监听的相对路径解析（`FileChangeModels.kt` 的 `relativePartsOf`）。
//!
//! 此前的修改：前缀裁剪从硬编码 `/` 改为平台分隔符 `File.separatorChar`，
//! 避免 Windows 上 `rootPath` 与 `abs` 用 `\` 拼出的前缀匹配不上。

use std::path::MAIN_SEPARATOR;

/// 把 `path` 相对 `root` 的路径拆成各级名称（空段过滤）。
///
/// 与 Kotlin 版 `relativePartsOf` 语义一致：
/// - `root` 末尾的分隔符先去掉；
/// - `path == root` → 空列表；
/// - 否则去掉 `root + 平台分隔符` 前缀，再按平台分隔符与 `/` 切分并过滤空段。
pub fn relative_parts_of(root: &str, path: &str) -> Vec<String> {
    let root_path = root.trim_end_matches(MAIN_SEPARATOR);
    let rel: &str = if path == root_path {
        ""
    } else {
        let prefix = format!("{root_path}{MAIN_SEPARATOR}");
        path.strip_prefix(&prefix).unwrap_or(path)
    };
    rel.split(|c| c == MAIN_SEPARATOR || c == '/')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_path_under_root() {
        let root = format!("/root/workspace{MAIN_SEPARATOR}");
        let path = format!("/root/workspace{MAIN_SEPARATOR}src{MAIN_SEPARATOR}main.rs");
        assert_eq!(relative_parts_of(&root, &path), vec!["src", "main.rs"]);
    }

    #[test]
    fn path_equal_to_root_is_empty() {
        let root = format!("/root/workspace{MAIN_SEPARATOR}");
        assert!(relative_parts_of(&root, "/root/workspace").is_empty());
    }

    #[test]
    fn path_uses_correct_separator_prefix() {
        // 修改前硬编码 `/` 前缀在非 `/` 平台上匹配失败；现在按平台分隔符裁剪。
        let root = "/root/workspace";
        let path = format!("/root/workspace{MAIN_SEPARATOR}a{MAIN_SEPARATOR}b{MAIN_SEPARATOR}c");
        assert_eq!(relative_parts_of(root, &path), vec!["a", "b", "c"]);
    }

    #[test]
    fn ignores_empty_segments() {
        let root = "/root/workspace";
        let path = format!("/root/workspace{MAIN_SEPARATOR}{MAIN_SEPARATOR}a{MAIN_SEPARATOR}{MAIN_SEPARATOR}b");
        assert_eq!(relative_parts_of(root, &path), vec!["a", "b"]);
    }

    #[test]
    fn path_outside_root_keeps_all_segments() {
        // Kotlin removePrefix 不匹配时返回原串，再 split/filter
        let root = "/root/workspace";
        let path = format!("/root/workspace2{MAIN_SEPARATOR}x");
        assert_eq!(relative_parts_of(root, &path), vec!["root", "workspace2", "x"]);
    }
}
