//! 应用标识常量（与 `app/build.gradle.kts` 的 `defaultConfig` / `applicationId` 对齐）。
//!
//! 版本号唯一事实源是仓库内手写的版本声明（2026-12 版本自动化清理后不再由 git tag 推导）：
//! 发版时 `VERSION_CODE` 与 `VERSION_NAME` 必须同步递增。Rust 重写版（v3）的打包脚本
//! `scripts/rust-package-apk.sh` 从这里读取版本号写入 AndroidManifest。

/// Android 包名（原 `applicationId`）。
pub const PACKAGE_NAME: &str = "com.shkmcode.app";

/// 应用显示名（对应 `res/values/strings.xml` 的 `app_name`）。
pub const APP_NAME: &str = "ShkmCode";

/// 版本名（原 `versionName`）。
pub const VERSION_NAME: &str = "3.0.0";

/// 版本号（原 `versionCode`）。
pub const VERSION_CODE: u32 = 18;

/// 最低支持的 Android API（原 `minSdk = 33`）。
pub const MIN_SDK: u32 = 33;

/// 目标 Android API（原 `targetSdk = 36`）。
pub const TARGET_SDK: u32 = 36;

/// 最高支持的 Android API（`maxSdkVersion = 37`）。
pub const MAX_SDK: u32 = 37;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_matches_kotlin_gradle_default_config() {
        assert_eq!(PACKAGE_NAME, "com.shkmcode.app");
        assert_eq!(APP_NAME, "ShkmCode");
        assert_eq!(VERSION_CODE, 18);
        assert_eq!(VERSION_NAME, "3.0.0");
        assert_eq!(MIN_SDK, 33);
        assert_eq!(TARGET_SDK, 36);
        assert_eq!(MAX_SDK, 37);
    }
}
