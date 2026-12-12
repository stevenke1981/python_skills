// intermediate.rs — 模組化 Rust 專案範例
//
// 展示一個具有 config、error 模組的應用程式結構。
// 在真實專案中，各模組會放在各自的檔案（src/config.rs、src/error.rs）中，
// 此處為了示範方便，以內嵌模組形式呈現。
//
// 對應的 Cargo.toml 依賴：
// [dependencies]
// anyhow = "1.0"
// thiserror = "2.0"
// serde = { version = "1.0", features = ["derive"] }

// === 錯誤定義模組 ===
mod error {
    use thiserror::Error;

    /// 應用程式自訂錯誤型別
    #[derive(Debug, Error)]
    pub enum AppError {
        /// 設定檔缺少必要欄位
        #[error("設定錯誤: {0}")]
        Config(String),

        /// 外部 IO 操作失敗
        #[error("IO 錯誤: {0}")]
        Io(#[from] std::io::Error),

        /// 數值解析失敗
        #[error("解析錯誤: {0}")]
        Parse(#[from] std::num::ParseIntError),
    }
}

// === 設定模組 ===
mod config {
    use super::error::AppError;
    use serde::Deserialize;

    /// 應用程式設定結構體
    #[derive(Debug, Clone, Deserialize)]
    pub struct Config {
        /// 應用程式名稱
        pub app_name: String,
        /// 伺服器監聽埠號
        pub port: u16,
        /// 是否啟用除錯模式
        pub debug: bool,
    }

    impl Config {
        /// 從環境變數載入設定
        /// 若環境變數不存在，使用預設值
        pub fn from_env() -> Result<Self, AppError> {
            // 讀取 APP_NAME，預設為 "my-app"
            let app_name = std::env::var("APP_NAME").unwrap_or_else(|_| "my-app".into());

            // 讀取 PORT，預設為 8080
            let port: u16 = std::env::var("PORT")
                .unwrap_or_else(|_| "8080".into())
                .parse()
                .map_err(|e| AppError::Parse(e))?;

            // 讀取 DEBUG，預設為 false
            let debug = std::env::var("DEBUG")
                .map(|v| v == "1" || v.to_lowercase() == "true")
                .unwrap_or(false);

            // 驗證埠號範圍
            if port == 0 {
                return Err(AppError::Config("埠號不可為 0".into()));
            }

            Ok(Self {
                app_name,
                port,
                debug,
            })
        }
    }

    impl Default for Config {
        /// 提供安全的預設值
        fn default() -> Self {
            Self {
                app_name: "my-app".into(),
                port: 8080,
                debug: false,
            }
        }
    }
}

// === 應用程式核心邏輯 ===
mod app {
    use super::config::Config;

    /// 應用程式狀態
    pub struct App {
        config: Config,
    }

    impl App {
        /// 根據設定建立應用程式實例
        pub fn new(config: Config) -> Self {
            Self { config }
        }

        /// 啟動應用程式
        pub fn run(&self) -> anyhow::Result<()> {
            println!(
                "[{}] 伺服器啟動於 port {}",
                self.config.app_name, self.config.port
            );

            if self.config.debug {
                println!("[DEBUG] 除錯模式已啟用");
                println!("[DEBUG] 完整設定: {:?}", self.config);
            }

            // 模擬應用程式主迴圈
            println!("應用程式正在運行... (按 Ctrl+C 結束)");
            Ok(())
        }
    }
}

// === 主程式入口 ===
fn main() -> anyhow::Result<()> {
    // 從環境變數載入設定，失敗時使用預設值
    let config = config::Config::from_env().unwrap_or_else(|err| {
        eprintln!("載入設定失敗: {}，使用預設值", err);
        config::Config::default()
    });

    // 建立並啟動應用程式
    let application = app::App::new(config);
    application.run()?;

    Ok(())
}

// === 單元測試 ===
#[cfg(test)]
mod tests {
    use super::config::Config;

    #[test]
    fn test_default_config() {
        // 驗證預設設定值
        let config = Config::default();
        assert_eq!(config.app_name, "my-app");
        assert_eq!(config.port, 8080);
        assert!(!config.debug);
    }

    #[test]
    fn test_config_from_env() {
        // 設定環境變數進行測試
        std::env::set_var("APP_NAME", "test-app");
        std::env::set_var("PORT", "3000");
        std::env::set_var("DEBUG", "true");

        let config = Config::from_env().expect("設定載入應成功");
        assert_eq!(config.app_name, "test-app");
        assert_eq!(config.port, 3000);
        assert!(config.debug);

        // 清除環境變數
        std::env::remove_var("APP_NAME");
        std::env::remove_var("PORT");
        std::env::remove_var("DEBUG");
    }
}
