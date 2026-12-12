// 使用 anyhow 進行應用層錯誤處理，展示 context chain 與多層錯誤傳播
// Edition: 2024
//
// Cargo.toml 依賴:
//   anyhow = "1.0"
//   thiserror = "2.0"
//   serde = { version = "1.0", features = ["derive"] }
//   serde_json = "1.0"

use anyhow::{Context, Result, bail, ensure};
use std::collections::HashMap;
use std::path::Path;
use thiserror::Error;

// ============================================================
// 設定結構與驗證
// ============================================================

/// 應用程式設定
#[derive(Debug)]
struct AppConfig {
    port: u16,
    db_url: String,
    max_connections: u32,
    log_level: String,
}

/// 從環境變數載入設定
/// 展示 context() 為每個可能失敗的操作附加說明
fn load_config() -> Result<AppConfig> {
    // context(): 為錯誤附加上下文，形成錯誤鏈
    let port: u16 = std::env::var("APP_PORT")
        .context("環境變數 APP_PORT 未設定")?
        .parse()
        .context("APP_PORT 必須是有效的埠號 (0-65535)")?;

    // ensure!: 條件不滿足時回傳 anyhow::Error
    ensure!(
        port >= 1024,
        "埠號 {port} 不可小於 1024（避免使用特權埠）"
    );

    let db_url = std::env::var("DATABASE_URL")
        .context("環境變數 DATABASE_URL 未設定")?;

    // bail!: 直接回傳錯誤（等同 return Err(anyhow!(...))）
    if db_url.is_empty() {
        bail!("DATABASE_URL 不可為空字串");
    }

    // with_context(): 延遲建構上下文訊息（效能更好）
    let max_connections: u32 = std::env::var("MAX_CONN")
        .unwrap_or_else(|_| "10".into()) // 提供預設值
        .parse()
        .with_context(|| {
            // 閉包只在出錯時才執行
            let raw = std::env::var("MAX_CONN").unwrap_or_default();
            format!("MAX_CONN 值 '{raw}' 不是有效的正整數")
        })?;

    let log_level = std::env::var("LOG_LEVEL")
        .unwrap_or_else(|_| "info".into());

    Ok(AppConfig {
        port,
        db_url,
        max_connections,
        log_level,
    })
}

// ============================================================
// 模擬資料庫連線（混合 thiserror + anyhow）
// ============================================================

/// Library 層仍使用 thiserror 定義具體錯誤
#[derive(Debug, Error)]
enum DbConnError {
    #[error("不支援的協定: {protocol}")]
    UnsupportedProtocol { protocol: String },

    #[error("連線被拒 ({host}:{port})")]
    ConnectionRefused { host: String, port: u16 },

    #[error("認證失敗: 使用者 '{user}'")]
    AuthFailed { user: String },
}

/// 模擬建立資料庫連線
fn connect_db(url: &str) -> std::result::Result<(), DbConnError> {
    if url.starts_with("postgres://") {
        Ok(())
    } else if url.starts_with("mysql://") {
        Err(DbConnError::ConnectionRefused {
            host: "localhost".into(),
            port: 3306,
        })
    } else {
        // 從 URL 擷取協定名稱
        let protocol = url.split("://").next().unwrap_or("unknown");
        Err(DbConnError::UnsupportedProtocol {
            protocol: protocol.into(),
        })
    }
}

// ============================================================
// 檔案處理（展示 IO 錯誤 + context）
// ============================================================

/// 讀取設定檔並解析為鍵值對
/// 展示如何為 IO 操作附加檔案路徑等上下文
fn read_config_file(path: &Path) -> Result<HashMap<String, String>> {
    // 為 IO 錯誤附加具體的檔案路徑
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("無法讀取設定檔: {}", path.display()))?;

    let mut map = HashMap::new();

    for (line_num, line) in content.lines().enumerate() {
        // 跳過空行與註解
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        // 解析 KEY=VALUE 格式
        let (key, value) = trimmed
            .split_once('=')
            .with_context(|| {
                format!(
                    "設定檔 {} 第 {} 行格式錯誤（預期 KEY=VALUE）: '{trimmed}'",
                    path.display(),
                    line_num + 1
                )
            })?;

        map.insert(key.trim().to_owned(), value.trim().to_owned());
    }

    ensure!(!map.is_empty(), "設定檔 {} 沒有任何有效項目", path.display());

    Ok(map)
}

// ============================================================
// 應用程式初始化（多層錯誤鏈）
// ============================================================

/// 初始化應用程式
/// 展示多層 context 如何形成完整的錯誤鏈
fn init_app() -> Result<()> {
    println!("[1] 載入設定...");
    let config = load_config()
        .context("應用程式初始化失敗: 設定載入階段")?;
    println!("  設定載入成功: port={}, db={}", config.port, config.db_url);

    println!("[2] 連線資料庫...");
    // thiserror 的 DbConnError 會自動轉為 anyhow::Error
    connect_db(&config.db_url)
        .with_context(|| {
            format!(
                "應用程式初始化失敗: 無法連線到 {}",
                config.db_url
            )
        })?;
    println!("  資料庫連線成功");

    println!("[3] 設定: max_conn={}, log={}", config.max_connections, config.log_level);
    println!("[✓] 應用程式啟動完成");

    Ok(())
}

// ============================================================
// 展示 anyhow 的 downcast 功能（從 anyhow::Error 還原具體類型）
// ============================================================

/// 嘗試連線並根據具體錯誤類型執行不同的恢復策略
fn connect_with_recovery(url: &str) -> Result<()> {
    match connect_db(url) {
        Ok(()) => Ok(()),
        Err(e) => {
            // 將 thiserror 的錯誤包入 anyhow
            let anyhow_err: anyhow::Error = e.into();

            // downcast_ref 嘗試還原具體類型
            if let Some(DbConnError::ConnectionRefused { host, port }) =
                anyhow_err.downcast_ref::<DbConnError>()
            {
                println!("  連線被拒 {host}:{port}，嘗試備援連線...");
                // 模擬備援成功
                Ok(())
            } else {
                // 無法恢復，向上傳播
                Err(anyhow_err.context("資料庫連線失敗且無法恢復"))
            }
        }
    }
}

// ============================================================
// 展示完整錯誤鏈輸出
// ============================================================

/// 印出 anyhow::Error 的完整錯誤鏈
fn print_full_error(err: &anyhow::Error) {
    eprintln!("錯誤發生！完整錯誤鏈:");
    for (i, cause) in err.chain().enumerate() {
        eprintln!("  [{i}] {cause}");
    }
    // 如果啟用了 RUST_BACKTRACE=1，也會包含 backtrace
    eprintln!("\nDebug 輸出:\n{err:?}");
}

// ============================================================
// main 使用 anyhow::Result 作為回傳型別
// ============================================================

fn main() -> Result<()> {
    // 設定測試用環境變數
    std::env::set_var("APP_PORT", "8080");
    std::env::set_var("DATABASE_URL", "postgres://localhost/mydb");

    println!("========== 場景 1: 正常啟動 ==========\n");
    if let Err(e) = init_app() {
        print_full_error(&e);
        // 不退出，繼續展示其他場景
    }

    println!("\n========== 場景 2: 連線恢復 ==========\n");
    // 測試 MySQL 連線被拒後的備援邏輯
    connect_with_recovery("mysql://localhost/mydb")?;
    println!("  備援連線成功");

    println!("\n========== 場景 3: 不支援的協定 ==========\n");
    if let Err(e) = connect_with_recovery("redis://localhost") {
        print_full_error(&e);
    }

    println!("\n========== 場景 4: 設定檔解析 ==========\n");
    // 嘗試讀取不存在的檔案，展示 IO 錯誤 + context
    let path = Path::new("/tmp/nonexistent.conf");
    match read_config_file(path) {
        Ok(map) => println!("設定: {map:?}"),
        Err(e) => {
            print_full_error(&e);
        }
    }

    println!("\n========== 場景 5: ensure! 埠號驗證 ==========\n");
    // 設定無效埠號
    std::env::set_var("APP_PORT", "80");
    match load_config() {
        Ok(cfg) => println!("設定: {cfg:?}"),
        Err(e) => {
            print_full_error(&e);
        }
    }

    // 還原正常設定以便 main 正常結束
    std::env::set_var("APP_PORT", "8080");

    println!("\n========== 所有場景展示完成 ==========");
    Ok(())
}
