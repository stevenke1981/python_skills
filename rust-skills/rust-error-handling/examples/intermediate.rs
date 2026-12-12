// 使用 thiserror 2.0 為 library crate 定義型別安全的自訂錯誤
// Edition: 2024
//
// Cargo.toml 依賴:
//   thiserror = "2.0"
//   serde_json = "1.0"

use std::io;
use thiserror::Error;

// ============================================================
// 第一層：底層資料庫錯誤
// ============================================================

/// 資料庫操作錯誤
/// 每個 variant 對應一種具體的失敗原因
#[derive(Debug, Error)]
pub enum DatabaseError {
    /// 連線建立失敗
    #[error("資料庫連線失敗: {0}")]
    ConnectionFailed(String),

    /// 查詢超過時間限制
    #[error("查詢逾時（已等待 {timeout_secs} 秒）")]
    QueryTimeout { timeout_secs: u64 },

    /// 指定 ID 的記錄不存在
    #[error("記錄未找到: id={id}")]
    NotFound { id: u64 },

    /// 底層 IO 錯誤（#[from] 自動實作 From<io::Error>）
    #[error("IO 錯誤")]
    Io(#[from] io::Error),

    /// SQL 語法錯誤
    #[error("SQL 錯誤: {query}")]
    SqlError { query: String },
}

// ============================================================
// 第二層：使用者服務錯誤（組合底層錯誤）
// ============================================================

/// 使用者服務的業務邏輯錯誤
/// 透過 #[from] 實現 DatabaseError -> UserServiceError 的自動轉換
#[derive(Debug, Error)]
pub enum UserServiceError {
    /// 資料庫層錯誤透傳
    #[error("資料庫錯誤: {0}")]
    Database(#[from] DatabaseError),

    /// 輸入驗證失敗
    #[error("驗證失敗: {0}")]
    Validation(String),

    /// 使用者名稱重複
    #[error("使用者 '{name}' 已存在")]
    DuplicateUser { name: String },

    /// 權限不足
    #[error("權限不足: 需要 '{required}' 權限")]
    PermissionDenied { required: String },
}

// ============================================================
// 第三層：API 層錯誤（附帶 HTTP 狀態碼概念）
// ============================================================

/// API 回應錯誤
/// 對外暴露的最上層錯誤，包含狀態碼資訊
#[derive(Debug, Error)]
pub enum ApiError {
    #[error("400 Bad Request: {0}")]
    BadRequest(String),

    #[error("404 Not Found: {0}")]
    NotFound(String),

    #[error("403 Forbidden: {0}")]
    Forbidden(String),

    #[error("500 Internal Server Error: {0}")]
    Internal(String),
}

// 手動實作 From，將業務錯誤映射到適當的 HTTP 語意
impl From<UserServiceError> for ApiError {
    fn from(err: UserServiceError) -> Self {
        match &err {
            UserServiceError::Validation(msg) => {
                ApiError::BadRequest(msg.clone())
            }
            UserServiceError::DuplicateUser { name } => {
                ApiError::BadRequest(format!("使用者 '{name}' 已存在"))
            }
            UserServiceError::PermissionDenied { required } => {
                ApiError::Forbidden(format!("需要 '{required}' 權限"))
            }
            UserServiceError::Database(db_err) => match db_err {
                DatabaseError::NotFound { id } => {
                    ApiError::NotFound(format!("記錄 {id} 不存在"))
                }
                _ => ApiError::Internal(err.to_string()),
            },
        }
    }
}

// ============================================================
// 模擬業務邏輯
// ============================================================

/// 模擬資料庫查詢使用者
fn db_find_user(id: u64) -> Result<String, DatabaseError> {
    match id {
        0 => Err(DatabaseError::NotFound { id }),
        999 => Err(DatabaseError::QueryTimeout { timeout_secs: 30 }),
        _ => Ok(format!("User-{id}")),
    }
}

/// 使用者服務：取得使用者顯示名稱
/// ? 運算子自動將 DatabaseError 轉換為 UserServiceError
fn get_user_display(id: u64) -> Result<String, UserServiceError> {
    // DatabaseError::NotFound 會透過 #[from] 自動轉為 UserServiceError::Database
    let name = db_find_user(id)?;

    // 業務邏輯驗證
    if name.is_empty() {
        return Err(UserServiceError::Validation(
            "使用者名稱不可為空".into(),
        ));
    }

    Ok(format!("顯示名稱: {name}"))
}

/// 使用者服務：建立新使用者
fn create_user(name: &str) -> Result<u64, UserServiceError> {
    // 輸入驗證
    if name.trim().is_empty() {
        return Err(UserServiceError::Validation(
            "名稱不可為空白".into(),
        ));
    }

    if name.len() > 50 {
        return Err(UserServiceError::Validation(
            "名稱不可超過 50 字元".into(),
        ));
    }

    // 模擬重複檢查
    if name == "admin" {
        return Err(UserServiceError::DuplicateUser {
            name: name.into(),
        });
    }

    // 模擬成功建立，回傳新 ID
    Ok(42)
}

/// API 層處理函式
/// ? 運算子搭配 From<UserServiceError> for ApiError 自動轉換
fn api_get_user(id: u64) -> Result<String, ApiError> {
    let display = get_user_display(id)?; // 自動轉為 ApiError
    Ok(format!(r#"{{"data": "{display}"}}"#))
}

/// 展示錯誤的 source chain（錯誤鏈）
fn print_error_chain(err: &dyn std::error::Error) {
    println!("錯誤: {err}");
    let mut current = err.source();
    let mut depth = 1;
    while let Some(cause) = current {
        println!("  原因 {depth}: {cause}");
        current = cause.source();
        depth += 1;
    }
}

fn main() {
    println!("=== 成功案例 ===");
    match api_get_user(1) {
        Ok(json) => println!("回應: {json}"),
        Err(e) => println!("錯誤: {e}"),
    }

    println!("\n=== NotFound 錯誤 ===");
    match api_get_user(0) {
        Ok(json) => println!("回應: {json}"),
        Err(e) => println!("錯誤: {e}"),
    }

    println!("\n=== QueryTimeout 錯誤 ===");
    match api_get_user(999) {
        Ok(json) => println!("回應: {json}"),
        Err(e) => println!("錯誤: {e}"),
    }

    println!("\n=== 驗證錯誤 ===");
    match create_user("") {
        Ok(id) => println!("建立成功: id={id}"),
        Err(e) => println!("錯誤: {e}"),
    }

    println!("\n=== 重複使用者錯誤 ===");
    match create_user("admin") {
        Ok(id) => println!("建立成功: id={id}"),
        Err(e) => println!("錯誤: {e}"),
    }

    println!("\n=== 錯誤鏈展示 ===");
    let db_err = DatabaseError::NotFound { id: 7 };
    let svc_err = UserServiceError::Database(db_err);
    print_error_chain(&svc_err);
}
