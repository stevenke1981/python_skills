// =============================================================================
// rust-crate-selection — Advanced 範例
// 多 crate 整合：axum + sqlx + tracing + serde 完整 API Server 骨架
// =============================================================================
//
// 對應的 Cargo.toml：
//
// [package]
// name = "api-server"
// version = "0.1.0"
// edition = "2021"
// rust-version = "1.75"
//
// [dependencies]
// axum = { version = "0.8", features = ["json"] }
// tokio = { version = "1.44", features = ["full"] }
// serde = { version = "1.0", features = ["derive"] }
// serde_json = "1.0"
// sqlx = { version = "0.8", default-features = false, features = [
//     "runtime-tokio", "postgres", "macros", "uuid", "chrono"
// ] }
// tracing = "0.1"
// tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }
// thiserror = "2.0"
// uuid = { version = "1.11", features = ["v4", "serde"] }
// chrono = { version = "0.4", features = ["serde"] }
// tower-http = { version = "0.6", features = ["cors", "trace", "timeout"] }

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

// =============================================================================
// 錯誤型別（thiserror 風格）
// =============================================================================

/// API 服務的統一錯誤型別
#[derive(Debug)]
enum ApiError {
    /// 資料庫查詢失敗
    Database(String),
    /// 找不到資源
    NotFound { resource: String, id: String },
    /// 請求資料驗證失敗
    Validation(Vec<String>),
    /// 內部伺服器錯誤
    Internal(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Database(msg) => write!(f, "資料庫錯誤: {msg}"),
            Self::NotFound { resource, id } => write!(f, "{resource} (id={id}) 不存在"),
            Self::Validation(errors) => write!(f, "驗證失敗: {}", errors.join(", ")),
            Self::Internal(msg) => write!(f, "內部錯誤: {msg}"),
        }
    }
}

impl std::error::Error for ApiError {}

/// API 錯誤的 HTTP 回應表示
impl ApiError {
    /// 轉換為 HTTP 狀態碼
    fn status_code(&self) -> u16 {
        match self {
            Self::Database(_) => 500,
            Self::NotFound { .. } => 404,
            Self::Validation(_) => 422,
            Self::Internal(_) => 500,
        }
    }

    /// 轉換為 JSON 回應
    fn to_response(&self) -> ErrorResponse {
        ErrorResponse {
            status: self.status_code(),
            error: self.to_string(),
        }
    }
}

// =============================================================================
// 資料模型（serde + sqlx 風格）
// =============================================================================

/// 使用者資料模型 — 對應資料庫的 users 表
///
/// 在實際專案中使用：
/// #[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[derive(Debug, Clone)]
struct User {
    /// 主鍵 UUID
    id: String,
    /// 使用者名稱
    username: String,
    /// 電子郵件
    email: String,
    /// 建立時間（ISO 8601 格式）
    created_at: String,
    /// 更新時間
    updated_at: String,
}

/// 建立使用者的請求 DTO
///
/// 在實際專案中使用：
/// #[derive(Debug, Deserialize, Validate)]
#[derive(Debug, Clone)]
struct CreateUserRequest {
    username: String,
    email: String,
}

impl CreateUserRequest {
    /// 驗證請求資料
    fn validate(&self) -> Result<(), ApiError> {
        let mut errors = Vec::new();

        if self.username.is_empty() {
            errors.push("username 不可為空".to_string());
        }
        if self.username.len() > 50 {
            errors.push("username 長度不可超過 50".to_string());
        }
        if !self.email.contains('@') {
            errors.push("email 格式不正確".to_string());
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(ApiError::Validation(errors))
        }
    }
}

/// 使用者列表回應 DTO
#[derive(Debug, Clone)]
struct UserListResponse {
    users: Vec<User>,
    total: usize,
    page: u32,
    per_page: u32,
}

/// 錯誤回應 DTO
#[derive(Debug, Clone)]
struct ErrorResponse {
    status: u16,
    error: String,
}

// =============================================================================
// 應用程式狀態（共享資源）
// =============================================================================

/// 應用程式共享狀態
///
/// 在實際專案中：
/// ```rust
/// struct AppState {
///     db: sqlx::PgPool,        // sqlx 連線池
///     config: AppConfig,        // 應用設定
/// }
/// ```
struct AppState {
    /// 模擬資料庫（實際使用 sqlx::PgPool）
    users: std::sync::Mutex<Vec<User>>,
    /// 日誌前綴（模擬設定）
    log_prefix: String,
}

impl AppState {
    fn new() -> Self {
        Self {
            users: std::sync::Mutex::new(Vec::new()),
            log_prefix: "[API]".to_string(),
        }
    }
}

// =============================================================================
// Repository 層（sqlx 風格）
// =============================================================================

/// 使用者 Repository — 封裝資料庫操作
///
/// 實際專案中的查詢範例：
/// ```rust
/// async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<User>, sqlx::Error> {
///     sqlx::query_as!(User, "SELECT * FROM users WHERE id = $1", id)
///         .fetch_optional(pool)
///         .await
/// }
/// ```
struct UserRepository;

impl UserRepository {
    /// 查詢所有使用者（模擬 sqlx::query_as!）
    fn find_all(state: &AppState, page: u32, per_page: u32) -> Result<UserListResponse, ApiError> {
        let users = state.users.lock().map_err(|e| {
            ApiError::Internal(format!("鎖定失敗: {e}"))
        })?;

        let total = users.len();
        let start = ((page - 1) * per_page) as usize;
        let end = (start + per_page as usize).min(total);

        let page_users = if start < total {
            users[start..end].to_vec()
        } else {
            Vec::new()
        };

        Ok(UserListResponse {
            users: page_users,
            total,
            page,
            per_page,
        })
    }

    /// 依 ID 查詢使用者
    fn find_by_id(state: &AppState, id: &str) -> Result<User, ApiError> {
        let users = state.users.lock().map_err(|e| {
            ApiError::Internal(format!("鎖定失敗: {e}"))
        })?;

        users
            .iter()
            .find(|u| u.id == id)
            .cloned()
            .ok_or_else(|| ApiError::NotFound {
                resource: "User".to_string(),
                id: id.to_string(),
            })
    }

    /// 建立使用者（模擬 INSERT）
    fn create(state: &AppState, req: &CreateUserRequest) -> Result<User, ApiError> {
        let mut users = state.users.lock().map_err(|e| {
            ApiError::Internal(format!("鎖定失敗: {e}"))
        })?;

        // 檢查使用者名稱唯一性
        if users.iter().any(|u| u.username == req.username) {
            return Err(ApiError::Validation(vec![
                format!("username '{}' 已被使用", req.username),
            ]));
        }

        let now = "2025-01-15T10:30:00Z".to_string();
        let user = User {
            id: format!("usr_{}", users.len() + 1),
            username: req.username.clone(),
            email: req.email.clone(),
            created_at: now.clone(),
            updated_at: now,
        };

        users.push(user.clone());
        Ok(user)
    }
}

// =============================================================================
// Handler 層（axum 風格）
// =============================================================================

/// 模擬 axum handler — 列出使用者
///
/// 實際 axum 程式碼：
/// ```rust
/// async fn list_users(
///     State(state): State<Arc<AppState>>,
///     Query(params): Query<PaginationParams>,
/// ) -> Result<Json<UserListResponse>, ApiError> {
///     let result = UserRepository::find_all(&state.db, params.page, params.per_page).await?;
///     Ok(Json(result))
/// }
/// ```
fn handle_list_users(state: &AppState) -> Result<UserListResponse, ApiError> {
    // 模擬 tracing::info! 結構化日誌
    println!("{} [INFO] handle_list_users 被呼叫", state.log_prefix);
    UserRepository::find_all(state, 1, 20)
}

/// 模擬 axum handler — 查詢單一使用者
fn handle_get_user(state: &AppState, id: &str) -> Result<User, ApiError> {
    println!("{} [INFO] handle_get_user id={id}", state.log_prefix);
    UserRepository::find_by_id(state, id)
}

/// 模擬 axum handler — 建立使用者
fn handle_create_user(state: &AppState, req: CreateUserRequest) -> Result<User, ApiError> {
    println!(
        "{} [INFO] handle_create_user username={}",
        state.log_prefix, req.username
    );

    // 驗證請求
    req.validate()?;

    // 建立使用者
    let user = UserRepository::create(state, &req)?;

    println!(
        "{} [INFO] 使用者已建立 id={} username={}",
        state.log_prefix, user.id, user.username
    );

    Ok(user)
}

// =============================================================================
// 路由設定（axum Router 風格）
// =============================================================================

/// 模擬 axum 路由表結構
///
/// 實際 axum 程式碼：
/// ```rust
/// fn create_router(state: Arc<AppState>) -> Router {
///     Router::new()
///         .route("/api/v1/users", get(list_users).post(create_user))
///         .route("/api/v1/users/{id}", get(get_user))
///         .route("/health", get(health_check))
///         .layer(TraceLayer::new_for_http())           // tower-http 追蹤
///         .layer(CorsLayer::permissive())               // CORS 中介層
///         .layer(TimeoutLayer::new(Duration::from_secs(30)))  // 超時
///         .with_state(state)
/// }
/// ```
fn print_routes() {
    println!("\n=== API 路由表 ===");
    println!("GET    /api/v1/users       → 列出使用者（分頁）");
    println!("POST   /api/v1/users       → 建立使用者");
    println!("GET    /api/v1/users/{{id}}  → 查詢單一使用者");
    println!("GET    /health             → 健康檢查");
}

// =============================================================================
// 初始化流程（tokio + tracing 風格）
// =============================================================================

/// 初始化追蹤系統
///
/// 實際程式碼：
/// ```rust
/// fn init_tracing() {
///     tracing_subscriber::fmt()
///         .with_env_filter(EnvFilter::from_default_env())
///         .with_target(true)
///         .with_thread_ids(true)
///         .json()  // JSON 格式（生產環境）
///         .init();
/// }
/// ```
fn init_tracing_mock() {
    println!("[TRACING] 初始化追蹤系統（env_filter = RUST_LOG）");
}

/// 初始化資料庫連線池
///
/// 實際程式碼：
/// ```rust
/// async fn init_db(database_url: &str) -> Result<PgPool, sqlx::Error> {
///     let pool = PgPoolOptions::new()
///         .max_connections(20)
///         .min_connections(5)
///         .acquire_timeout(Duration::from_secs(3))
///         .connect(database_url)
///         .await?;
///     sqlx::migrate!().run(&pool).await?;
///     Ok(pool)
/// }
/// ```
fn init_db_mock() {
    println!("[DB] 初始化 PostgreSQL 連線池（max=20, min=5）");
    println!("[DB] 執行資料庫遷移...");
}

// =============================================================================
// 主程式
// =============================================================================

/// 完整 API Server 啟動流程
///
/// 實際的 async main：
/// ```rust
/// #[tokio::main]
/// async fn main() -> anyhow::Result<()> {
///     init_tracing();
///     let pool = init_db(&std::env::var("DATABASE_URL")?).await?;
///     let state = Arc::new(AppState { db: pool });
///     let app = create_router(state);
///     let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
///     tracing::info!("伺服器啟動於 http://0.0.0.0:3000");
///     axum::serve(listener, app).await?;
///     Ok(())
/// }
/// ```
fn main() {
    println!("=== Rust 多 Crate 整合 API Server 示範 ===\n");

    // 第一步：初始化追蹤
    init_tracing_mock();

    // 第二步：初始化資料庫
    init_db_mock();

    // 第三步：建立應用狀態
    let state = AppState::new();
    println!("\n[APP] 應用狀態已建立");

    // 顯示路由表
    print_routes();

    // 模擬 API 呼叫流程
    println!("\n=== 模擬 API 呼叫 ===\n");

    // 建立使用者
    let req1 = CreateUserRequest {
        username: "alice".to_string(),
        email: "alice@example.com".to_string(),
    };
    match handle_create_user(&state, req1) {
        Ok(user) => println!("✓ 建立成功: {:?}\n", user),
        Err(e) => println!("✗ 建立失敗: {e}\n"),
    }

    let req2 = CreateUserRequest {
        username: "bob".to_string(),
        email: "bob@example.com".to_string(),
    };
    match handle_create_user(&state, req2) {
        Ok(user) => println!("✓ 建立成功: {:?}\n", user),
        Err(e) => println!("✗ 建立失敗: {e}\n"),
    }

    // 列出所有使用者
    match handle_list_users(&state) {
        Ok(resp) => {
            println!("✓ 使用者列表（共 {} 人）:", resp.total);
            for user in &resp.users {
                println!("  - {} ({})", user.username, user.email);
            }
            println!();
        }
        Err(e) => println!("✗ 列出失敗: {e}\n"),
    }

    // 查詢單一使用者
    match handle_get_user(&state, "usr_1") {
        Ok(user) => println!("✓ 查詢成功: {:?}\n", user),
        Err(e) => println!("✗ 查詢失敗: {e}\n"),
    }

    // 查詢不存在的使用者
    match handle_get_user(&state, "usr_999") {
        Ok(user) => println!("✓ 查詢成功: {:?}\n", user),
        Err(e) => println!("✗ 預期錯誤: {e} (HTTP {})\n", e.status_code()),
    }

    // 驗證失敗案例
    let bad_req = CreateUserRequest {
        username: "".to_string(),
        email: "not-an-email".to_string(),
    };
    match handle_create_user(&state, bad_req) {
        Ok(_) => println!("✗ 不應到達此處"),
        Err(e) => println!("✓ 驗證攔截: {e} (HTTP {})\n", e.status_code()),
    }

    // 重複使用者名稱
    let dup_req = CreateUserRequest {
        username: "alice".to_string(),
        email: "alice2@example.com".to_string(),
    };
    match handle_create_user(&state, dup_req) {
        Ok(_) => println!("✗ 不應到達此處"),
        Err(e) => println!("✓ 唯一性驗證: {e} (HTTP {})\n", e.status_code()),
    }

    println!("=== 示範結束 ===");
    println!("\n提示：此範例為同步模擬。實際專案中所有 handler 和 repository");
    println!("方法皆為 async fn，搭配 tokio runtime 與 sqlx 非同步連線池運作。");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 建立測試用的 AppState
    fn test_state() -> AppState {
        AppState::new()
    }

    /// 測試建立使用者成功流程
    #[test]
    fn test_create_user_success() {
        let state = test_state();
        let req = CreateUserRequest {
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
        };
        let result = handle_create_user(&state, req);
        assert!(result.is_ok());
        let user = result.unwrap();
        assert_eq!(user.username, "testuser");
        assert_eq!(user.email, "test@example.com");
    }

    /// 測試驗證失敗：空使用者名稱
    #[test]
    fn test_create_user_validation_empty_name() {
        let state = test_state();
        let req = CreateUserRequest {
            username: "".to_string(),
            email: "test@example.com".to_string(),
        };
        let result = handle_create_user(&state, req);
        assert!(result.is_err());
    }

    /// 測試驗證失敗：無效 email
    #[test]
    fn test_create_user_validation_bad_email() {
        let state = test_state();
        let req = CreateUserRequest {
            username: "user".to_string(),
            email: "not-email".to_string(),
        };
        let result = handle_create_user(&state, req);
        assert!(result.is_err());
    }

    /// 測試查詢不存在的使用者回傳 NotFound
    #[test]
    fn test_get_user_not_found() {
        let state = test_state();
        let result = handle_get_user(&state, "nonexistent");
        assert!(result.is_err());
        match result.unwrap_err() {
            ApiError::NotFound { resource, id } => {
                assert_eq!(resource, "User");
                assert_eq!(id, "nonexistent");
            }
            other => panic!("預期 NotFound，實際: {other:?}"),
        }
    }

    /// 測試列表返回正確分頁結果
    #[test]
    fn test_list_users_pagination() {
        let state = test_state();

        // 建立 3 個使用者
        for i in 1..=3 {
            let req = CreateUserRequest {
                username: format!("user{i}"),
                email: format!("user{i}@example.com"),
            };
            handle_create_user(&state, req).unwrap();
        }

        let result = handle_list_users(&state);
        assert!(result.is_ok());
        let resp = result.unwrap();
        assert_eq!(resp.total, 3);
        assert_eq!(resp.users.len(), 3);
    }

    /// 測試重複使用者名稱被拒絕
    #[test]
    fn test_duplicate_username_rejected() {
        let state = test_state();

        let req = CreateUserRequest {
            username: "duplicate".to_string(),
            email: "first@example.com".to_string(),
        };
        handle_create_user(&state, req).unwrap();

        let req2 = CreateUserRequest {
            username: "duplicate".to_string(),
            email: "second@example.com".to_string(),
        };
        let result = handle_create_user(&state, req2);
        assert!(result.is_err());
    }
}
