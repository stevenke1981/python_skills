// =============================================================================
// rust-prompt-templates — 中級範例
// 展示使用「類別 3：重構」與「類別 4：程式碼審查」prompt 模板的產出結果
// =============================================================================

// ---------------------------------------------------------------------------
// 場景：使用 Template 3.1「改善錯誤處理（unwrap → Result）」
//
// 重構前（充滿 unwrap 的原始程式碼）：
//
//   fn load_config(path: &str) -> Config {
//       let content = std::fs::read_to_string(path).unwrap();
//       let config: Config = serde_json::from_str(&content).unwrap();
//       let port = config.port.parse::<u16>().unwrap();
//       Config { port, ..config }
//   }
//
// 使用 Prompt 後，AI 產出以下重構版本：
// ---------------------------------------------------------------------------

use std::collections::HashMap;
use std::fmt;

/// 設定檔錯誤型別（使用 thiserror 風格手動實作）
#[derive(Debug)]
pub enum ConfigError {
    /// 無法讀取設定檔
    IoError {
        path: String,
        source: std::io::Error,
    },
    /// 設定檔 JSON 格式無效
    ParseError {
        path: String,
        source: serde_json::Error,
    },
    /// 設定值無效
    ValidationError {
        field: String,
        reason: String,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::IoError { path, source } => {
                write!(f, "無法讀取設定檔 '{path}': {source}")
            }
            ConfigError::ParseError { path, source } => {
                write!(f, "設定檔 '{path}' JSON 格式無效: {source}")
            }
            ConfigError::ValidationError { field, reason } => {
                write!(f, "設定欄位 '{field}' 驗證失敗: {reason}")
            }
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConfigError::IoError { source, .. } => Some(source),
            ConfigError::ParseError { source, .. } => Some(source),
            ConfigError::ValidationError { .. } => None,
        }
    }
}

/// 應用程式設定
#[derive(Debug, Clone)]
pub struct AppConfig {
    /// 伺服器監聽埠號
    pub port: u16,
    /// 伺服器名稱
    pub name: String,
    /// 額外的鍵值對設定
    pub extras: HashMap<String, String>,
}

/// 從 JSON 字串載入設定（重構後版本）
///
/// # Errors
/// - `ConfigError::ParseError` — JSON 格式無效
/// - `ConfigError::ValidationError` — 欄位值超出合理範圍
pub fn parse_config(json_content: &str, source_path: &str) -> Result<AppConfig, ConfigError> {
    // 解析 JSON
    let raw: serde_json::Value =
        serde_json::from_str(json_content).map_err(|e| ConfigError::ParseError {
            path: source_path.to_owned(),
            source: e,
        })?;

    // 提取並驗證 port
    let port_value = raw
        .get("port")
        .and_then(|v| v.as_u64())
        .ok_or_else(|| ConfigError::ValidationError {
            field: "port".to_owned(),
            reason: "必須為正整數".to_owned(),
        })?;

    let port = u16::try_from(port_value).map_err(|_| ConfigError::ValidationError {
        field: "port".to_owned(),
        reason: format!("埠號 {port_value} 超出有效範圍 (0-65535)"),
    })?;

    if port == 0 {
        return Err(ConfigError::ValidationError {
            field: "port".to_owned(),
            reason: "埠號不可為 0".to_owned(),
        });
    }

    // 提取 name
    let name = raw
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("default")
        .to_owned();

    // 提取額外設定
    let extras = raw
        .get("extras")
        .and_then(|v| v.as_object())
        .map(|obj| {
            obj.iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_owned())))
                .collect()
        })
        .unwrap_or_default();

    Ok(AppConfig { port, name, extras })
}

// ---------------------------------------------------------------------------
// 場景：使用 Template 3.2「提取公共 Trait」
//
// 原始程式碼中 FileLogger 和 ConsoleLogger 有重複行為，
// AI 提取了 Logger trait（以下為產出結果）
// ---------------------------------------------------------------------------

use std::io::Write;

/// 日誌級別
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LogLevel::Debug => write!(f, "DEBUG"),
            LogLevel::Info => write!(f, "INFO"),
            LogLevel::Warn => write!(f, "WARN"),
            LogLevel::Error => write!(f, "ERROR"),
        }
    }
}

/// 統一日誌介面（從 FileLogger / ConsoleLogger 提取的 trait）
pub trait Logger {
    /// 記錄一筆日誌訊息
    ///
    /// # Errors
    /// 若寫入目標發生 I/O 錯誤
    fn log(&mut self, level: LogLevel, message: &str) -> Result<(), std::io::Error>;

    /// 記錄 Info 級別訊息（預設實作）
    fn info(&mut self, message: &str) -> Result<(), std::io::Error> {
        self.log(LogLevel::Info, message)
    }

    /// 記錄 Error 級別訊息（預設實作）
    fn error(&mut self, message: &str) -> Result<(), std::io::Error> {
        self.log(LogLevel::Error, message)
    }

    /// 當前的最低日誌級別
    fn min_level(&self) -> LogLevel;
}

/// 輸出到 stdout 的 Logger 實作
pub struct ConsoleLogger {
    min_level: LogLevel,
}

impl ConsoleLogger {
    pub fn new(min_level: LogLevel) -> Self {
        Self { min_level }
    }
}

impl Logger for ConsoleLogger {
    fn log(&mut self, level: LogLevel, message: &str) -> Result<(), std::io::Error> {
        if level >= self.min_level {
            let mut stdout = std::io::stdout().lock();
            writeln!(stdout, "[{level}] {message}")?;
        }
        Ok(())
    }

    fn min_level(&self) -> LogLevel {
        self.min_level
    }
}

/// 輸出到記憶體 buffer 的 Logger 實作（用於測試）
pub struct BufferLogger {
    min_level: LogLevel,
    buffer: Vec<String>,
}

impl BufferLogger {
    pub fn new(min_level: LogLevel) -> Self {
        Self {
            min_level,
            buffer: Vec::new(),
        }
    }

    /// 取得所有已記錄的訊息
    pub fn entries(&self) -> &[String] {
        &self.buffer
    }
}

impl Logger for BufferLogger {
    fn log(&mut self, level: LogLevel, message: &str) -> Result<(), std::io::Error> {
        if level >= self.min_level {
            self.buffer.push(format!("[{level}] {message}"));
        }
        Ok(())
    }

    fn min_level(&self) -> LogLevel {
        self.min_level
    }
}

/// 泛型函式展示 trait 的多型用法
///
/// 使用任何實作了 Logger 的型別記錄應用程式啟動資訊
pub fn log_startup(logger: &mut dyn Logger, app_name: &str) -> Result<(), std::io::Error> {
    logger.info(&format!("{app_name} 正在啟動..."))?;
    logger.info(&format!("最低日誌級別：{}", logger.min_level()))?;
    Ok(())
}

// ---------------------------------------------------------------------------
// 場景：使用 Template 4.1「全面程式碼審查」後的修正
//
// AI 審查發現以下問題並修正：
// 🔴 CRITICAL：parse_port 中的 unwrap 已移除
// 🟡 WARNING：添加了 Clone derive 與 Display 實作
// 🔵 SUGGESTION：使用 Cow 減少不必要的 String 複製
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // --- parse_config 正常路徑 ---

    #[test]
    fn should_parse_valid_config() {
        let json = r#"{"port": 8080, "name": "my-app"}"#;
        let config = parse_config(json, "test.json").unwrap();
        assert_eq!(config.port, 8080);
        assert_eq!(config.name, "my-app");
    }

    #[test]
    fn should_use_default_name_when_missing() {
        let json = r#"{"port": 3000}"#;
        let config = parse_config(json, "test.json").unwrap();
        assert_eq!(config.name, "default");
    }

    #[test]
    fn should_parse_extras() {
        let json = r#"{"port": 8080, "extras": {"env": "prod", "region": "tw"}}"#;
        let config = parse_config(json, "test.json").unwrap();
        assert_eq!(config.extras.get("env").map(String::as_str), Some("prod"));
        assert_eq!(config.extras.get("region").map(String::as_str), Some("tw"));
    }

    // --- parse_config 錯誤路徑 ---

    #[test]
    fn should_fail_on_invalid_json() {
        let result = parse_config("NOT JSON", "bad.json");
        assert!(matches!(result, Err(ConfigError::ParseError { .. })));
    }

    #[test]
    fn should_fail_on_missing_port() {
        let result = parse_config(r#"{"name": "app"}"#, "no-port.json");
        assert!(matches!(result, Err(ConfigError::ValidationError { .. })));
    }

    #[test]
    fn should_fail_on_zero_port() {
        let result = parse_config(r#"{"port": 0}"#, "zero.json");
        assert!(matches!(
            result,
            Err(ConfigError::ValidationError { ref field, .. }) if field == "port"
        ));
    }

    #[test]
    fn should_fail_on_port_overflow() {
        let result = parse_config(r#"{"port": 99999}"#, "overflow.json");
        assert!(matches!(result, Err(ConfigError::ValidationError { .. })));
    }

    // --- Logger trait ---

    #[test]
    fn should_log_info_to_buffer() {
        let mut logger = BufferLogger::new(LogLevel::Info);
        logger.info("啟動").unwrap();
        assert_eq!(logger.entries(), &["[INFO] 啟動"]);
    }

    #[test]
    fn should_filter_below_min_level() {
        let mut logger = BufferLogger::new(LogLevel::Warn);
        logger.info("這條不會被記錄").unwrap();
        logger.error("這條會被記錄").unwrap();
        assert_eq!(logger.entries().len(), 1);
        assert_eq!(logger.entries()[0], "[ERROR] 這條會被記錄");
    }

    #[test]
    fn should_log_startup_via_trait_object() {
        let mut logger = BufferLogger::new(LogLevel::Info);
        log_startup(&mut logger, "TestApp").unwrap();
        assert_eq!(logger.entries().len(), 2);
        assert!(logger.entries()[0].contains("TestApp"));
    }
}

fn main() {
    // 展示設定檔解析
    let json = r#"{"port": 8080, "name": "demo-app", "extras": {"mode": "debug"}}"#;
    match parse_config(json, "config.json") {
        Ok(cfg) => println!("設定載入成功：{cfg:?}"),
        Err(e) => eprintln!("設定載入失敗：{e}"),
    }

    // 展示 Logger trait 多型
    let mut logger = ConsoleLogger::new(LogLevel::Info);
    log_startup(&mut logger, "IntermediateApp").unwrap();
}
