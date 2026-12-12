// =============================================================================
// rust-crate-selection — Intermediate 範例
// 示範 Features 管理、Optional Dependencies、條件編譯
// =============================================================================

// -----------------------------------------------------------------------------
// 對應的 Cargo.toml 設定
// -----------------------------------------------------------------------------
//
// [package]
// name = "configurable-lib"
// version = "0.1.0"
// edition = "2021"
//
// [features]
// default = ["json"]                  # 預設啟用 JSON 支援
// json = ["dep:serde_json"]           # json feature 啟用 serde_json 依賴
// yaml = ["dep:serde_yaml"]           # yaml feature 啟用 serde_yaml 依賴
// toml-config = ["dep:toml"]          # toml 設定檔支援
// full = ["json", "yaml", "toml-config"]  # 一次啟用所有格式
// tracing-log = ["dep:tracing"]       # 可選的結構化追蹤
//
// [dependencies]
// serde = { version = "1.0", features = ["derive"] }
// thiserror = "2.0"
//
// # 可選依賴：由 features 控制是否編譯
// serde_json = { version = "1.0", optional = true }
// serde_yaml = { version = "0.9", optional = true }
// toml = { version = "0.8", optional = true }
// tracing = { version = "0.1", optional = true }
//
// [dev-dependencies]
// # 測試時啟用所有格式，確保全部路徑覆蓋
// configurable-lib = { path = ".", features = ["full", "tracing-log"] }
// tempfile = "3.14"

use std::collections::HashMap;

/// 自訂錯誤型別
#[derive(Debug)]
enum ConfigError {
    /// 不支援的格式（未啟用對應 feature）
    UnsupportedFormat(String),
    /// 解析失敗
    ParseError(String),
    /// IO 錯誤
    IoError(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedFormat(fmt) => write!(f, "不支援的格式: {fmt}（請啟用對應 feature）"),
            Self::ParseError(msg) => write!(f, "解析錯誤: {msg}"),
            Self::IoError(msg) => write!(f, "IO 錯誤: {msg}"),
        }
    }
}

impl std::error::Error for ConfigError {}

/// 設定值容器
#[derive(Debug, Clone)]
struct Config {
    values: HashMap<String, String>,
}

impl Config {
    fn new() -> Self {
        Self {
            values: HashMap::new(),
        }
    }

    fn set(&mut self, key: &str, value: &str) {
        self.values.insert(key.to_string(), value.to_string());
    }

    fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(|s| s.as_str())
    }
}

// -----------------------------------------------------------------------------
// 條件編譯區塊：根據啟用的 feature 提供不同的序列化能力
// -----------------------------------------------------------------------------

/// 從 JSON 字串解析設定（需啟用 "json" feature）
#[cfg(feature = "json")]
fn parse_json_config(input: &str) -> Result<Config, ConfigError> {
    // 在實際程式碼中，這裡會使用 serde_json::from_str
    // 此處模擬解析邏輯
    log_trace("正在解析 JSON 設定...");
    let mut config = Config::new();
    // 模擬解析簡單 key-value JSON
    if input.contains('{') && input.contains('}') {
        config.set("source", "json");
        config.set("raw", input);
        Ok(config)
    } else {
        Err(ConfigError::ParseError("無效的 JSON 格式".to_string()))
    }
}

/// 從 YAML 字串解析設定（需啟用 "yaml" feature）
#[cfg(feature = "yaml")]
fn parse_yaml_config(input: &str) -> Result<Config, ConfigError> {
    log_trace("正在解析 YAML 設定...");
    let mut config = Config::new();
    if input.contains(':') {
        config.set("source", "yaml");
        config.set("raw", input);
        Ok(config)
    } else {
        Err(ConfigError::ParseError("無效的 YAML 格式".to_string()))
    }
}

/// 從 TOML 字串解析設定（需啟用 "toml-config" feature）
#[cfg(feature = "toml-config")]
fn parse_toml_config(input: &str) -> Result<Config, ConfigError> {
    log_trace("正在解析 TOML 設定...");
    let mut config = Config::new();
    if input.contains('=') {
        config.set("source", "toml");
        config.set("raw", input);
        Ok(config)
    } else {
        Err(ConfigError::ParseError("無效的 TOML 格式".to_string()))
    }
}

// -----------------------------------------------------------------------------
// 追蹤日誌: 根據 tracing-log feature 切換實作
// -----------------------------------------------------------------------------

/// 當 tracing feature 啟用時，使用結構化追蹤
#[cfg(feature = "tracing-log")]
fn log_trace(msg: &str) {
    // 實際程式碼：tracing::debug!(message = msg, "config_parse");
    println!("[TRACE] {msg}");
}

/// 未啟用 tracing 時，使用簡單的 println
#[cfg(not(feature = "tracing-log"))]
fn log_trace(msg: &str) {
    println!("[LOG] {msg}");
}

// -----------------------------------------------------------------------------
// 統一入口：自動偵測格式並分派到對應的解析器
// -----------------------------------------------------------------------------

/// 根據副檔名自動選擇解析器
fn parse_config(content: &str, extension: &str) -> Result<Config, ConfigError> {
    match extension {
        // JSON 解析器：僅在 feature 啟用時可用
        #[cfg(feature = "json")]
        "json" => parse_json_config(content),

        // YAML 解析器：僅在 feature 啟用時可用
        #[cfg(feature = "yaml")]
        "yaml" | "yml" => parse_yaml_config(content),

        // TOML 解析器：僅在 feature 啟用時可用
        #[cfg(feature = "toml-config")]
        "toml" => parse_toml_config(content),

        // 未啟用對應 feature 或不認識的格式
        other => Err(ConfigError::UnsupportedFormat(other.to_string())),
    }
}

/// 在編譯期檢查支援的格式清單
fn supported_formats() -> Vec<&'static str> {
    let mut formats = Vec::new();

    #[cfg(feature = "json")]
    formats.push("json");

    #[cfg(feature = "yaml")]
    formats.push("yaml");

    #[cfg(feature = "toml-config")]
    formats.push("toml");

    formats
}

// -----------------------------------------------------------------------------
// 平台特定依賴示例（條件編譯 + target 平台）
// -----------------------------------------------------------------------------
//
// 在 Cargo.toml 中：
//
// [target.'cfg(windows)'.dependencies]
// winapi = { version = "0.3", features = ["wincon"] }
//
// [target.'cfg(unix)'.dependencies]
// nix = { version = "0.29", features = ["signal"] }

/// 取得平台特定的設定路徑
fn default_config_path() -> String {
    #[cfg(target_os = "windows")]
    {
        // Windows: %APPDATA%\myapp\config.toml
        "C:\\Users\\user\\AppData\\Roaming\\myapp\\config.toml".to_string()
    }

    #[cfg(target_os = "macos")]
    {
        // macOS: ~/Library/Application Support/myapp/config.toml
        "/Users/user/Library/Application Support/myapp/config.toml".to_string()
    }

    #[cfg(target_os = "linux")]
    {
        // Linux: ~/.config/myapp/config.toml
        "/home/user/.config/myapp/config.toml".to_string()
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        "./config.toml".to_string()
    }
}

fn main() {
    println!("=== Rust Crate Feature 管理示範 ===\n");

    // 顯示編譯期啟用的格式
    let formats = supported_formats();
    println!("已啟用的設定格式: {:?}", formats);
    println!("預設設定路徑: {}\n", default_config_path());

    // 測試 JSON 解析（僅在 feature 啟用時編譯）
    #[cfg(feature = "json")]
    {
        println!("--- JSON 解析測試 ---");
        match parse_config(r#"{"key": "value"}"#, "json") {
            Ok(config) => println!("成功: {:?}", config),
            Err(e) => println!("失敗: {e}"),
        }
    }

    // 測試不支援的格式
    println!("\n--- 不支援的格式測試 ---");
    match parse_config("content", "xml") {
        Ok(_) => println!("不應到達此處"),
        Err(e) => println!("預期錯誤: {e}"),
    }

    // 示範：編譯期 feature 驗證
    // 如果同時需要 JSON 和 YAML，可用 cfg_attr 確認
    #[cfg(all(feature = "json", feature = "yaml"))]
    println!("\n已啟用 JSON + YAML 完整格式支援");

    #[cfg(not(any(feature = "json", feature = "yaml", feature = "toml-config")))]
    compile_error!("至少需要啟用一種格式 feature: json, yaml, 或 toml-config");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 測試支援的格式列表不為空（至少啟用了 default feature）
    #[test]
    fn test_supported_formats_not_empty() {
        let formats = supported_formats();
        assert!(
            !formats.is_empty(),
            "至少應有一種格式被啟用"
        );
    }

    /// 測試 JSON 解析（需 json feature）
    #[cfg(feature = "json")]
    #[test]
    fn test_json_parsing() {
        let result = parse_config(r#"{"name": "test"}"#, "json");
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.get("source"), Some("json"));
    }

    /// 測試不支援的格式回傳正確錯誤
    #[test]
    fn test_unsupported_format() {
        let result = parse_config("data", "xml");
        assert!(result.is_err());
    }

    /// 測試 Config 基本操作
    #[test]
    fn test_config_get_set() {
        let mut config = Config::new();
        config.set("key", "value");
        assert_eq!(config.get("key"), Some("value"));
        assert_eq!(config.get("missing"), None);
    }
}
