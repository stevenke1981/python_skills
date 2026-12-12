// =============================================================================
// rust-prompt-templates — 進階範例
// 展示「多步驟 Prompt Chain」工作流程的產出結果
//
// 場景：建構一個型別安全的 HTTP 路由分派器（Type-safe Router）
//
// Prompt Chain 步驟：
//   Step 1（類別 1 — 程式碼生成）：設計核心型別與 trait 介面
//   Step 2（類別 6 — 效能優化）：用 HashMap 優化路由查找
//   Step 3（類別 3 — 重構）：加入泛型中介層（Middleware）支援
//   Step 4（類別 5 — 文件生成）：為公開 API 生成完整文件
//   Step 5（類別 7 — 測試撰寫）：生成單元測試與屬性測試
//   Step 6（類別 4 — 程式碼審查）：最終審查並修正
// =============================================================================

use std::collections::HashMap;
use std::fmt;

// ===========================================================================
// Step 1 產出：核心型別定義
// Prompt：「設計一個型別安全的路由分派器，支援 GET/POST/PUT/DELETE，
//          路由處理函式接受 Request 回傳 Result<Response, RouterError>」
// ===========================================================================

/// HTTP 方法列舉
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Method {
    Get,
    Post,
    Put,
    Delete,
}

impl fmt::Display for Method {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Method::Get => write!(f, "GET"),
            Method::Post => write!(f, "POST"),
            Method::Put => write!(f, "PUT"),
            Method::Delete => write!(f, "DELETE"),
        }
    }
}

/// 簡化的 HTTP 請求
#[derive(Debug, Clone)]
pub struct Request {
    /// HTTP 方法
    pub method: Method,
    /// 請求路徑（不含 query string）
    pub path: String,
    /// 請求主體（可能為空）
    pub body: Option<String>,
    /// 請求標頭
    pub headers: HashMap<String, String>,
}

impl Request {
    /// 建立新請求
    pub fn new(method: Method, path: impl Into<String>) -> Self {
        Self {
            method,
            path: path.into(),
            body: None,
            headers: HashMap::new(),
        }
    }

    /// 設定請求主體（Builder 風格）
    pub fn with_body(mut self, body: impl Into<String>) -> Self {
        self.body = Some(body.into());
        self
    }

    /// 加入標頭（Builder 風格）
    pub fn with_header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.insert(key.into(), value.into());
        self
    }
}

/// HTTP 回應狀態碼
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusCode(pub u16);

impl StatusCode {
    pub const OK: Self = Self(200);
    pub const CREATED: Self = Self(201);
    pub const BAD_REQUEST: Self = Self(400);
    pub const NOT_FOUND: Self = Self(404);
    pub const METHOD_NOT_ALLOWED: Self = Self(405);
    pub const INTERNAL_ERROR: Self = Self(500);
}

/// 簡化的 HTTP 回應
#[derive(Debug, Clone)]
pub struct Response {
    /// 狀態碼
    pub status: StatusCode,
    /// 回應主體
    pub body: String,
}

impl Response {
    /// 建立指定狀態碼與主體的回應
    pub fn new(status: StatusCode, body: impl Into<String>) -> Self {
        Self {
            status,
            body: body.into(),
        }
    }

    /// 建立 200 OK 回應
    pub fn ok(body: impl Into<String>) -> Self {
        Self::new(StatusCode::OK, body)
    }

    /// 建立 404 Not Found 回應
    pub fn not_found() -> Self {
        Self::new(StatusCode::NOT_FOUND, "Not Found")
    }
}

/// 路由器錯誤型別
#[derive(Debug)]
pub enum RouterError {
    /// 找不到符合的路由
    NotFound { method: Method, path: String },
    /// 路徑存在但方法不允許
    MethodNotAllowed { method: Method, path: String },
    /// 處理函式內部錯誤
    HandlerError { message: String },
}

impl fmt::Display for RouterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RouterError::NotFound { method, path } => {
                write!(f, "路由不存在：{method} {path}")
            }
            RouterError::MethodNotAllowed { method, path } => {
                write!(f, "方法不允許：{method} {path}")
            }
            RouterError::HandlerError { message } => {
                write!(f, "處理錯誤：{message}")
            }
        }
    }
}

impl std::error::Error for RouterError {}

// ===========================================================================
// Step 2 產出：效能優化 — 用 HashMap 做 O(1) 路由查找
// Prompt：「分析 Router 的效能瓶頸，目前使用 Vec 線性搜尋路由表。
//          建議使用 HashMap<(Method, Path), Handler> 優化為 O(1) 查找」
// ===========================================================================

/// 路由處理函式的型別別名
///
/// 每個 handler 接收 `Request` 回傳 `Result<Response, RouterError>`
type Handler = Box<dyn Fn(&Request) -> Result<Response, RouterError> + Send + Sync>;

/// (Method, Path) 作為路由表的複合鍵
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct RouteKey {
    method: Method,
    path: String,
}

// ===========================================================================
// Step 3 產出：加入中介層支援
// Prompt：「重構 Router，加入 Middleware trait，支援 before/after 攔截，
//          中介層可以組合（Chain of Responsibility），不要用 unwrap」
// ===========================================================================

/// 中介層介面
///
/// 中介層可在 handler 執行前後進行攔截處理（日誌、認證、CORS 等）
pub trait Middleware: Send + Sync {
    /// 在 handler 之前執行，回傳 None 表示繼續，Some(Response) 表示短路回應
    fn before(&self, req: &Request) -> Result<Option<Response>, RouterError>;

    /// 在 handler 之後執行，可修改回應
    fn after(&self, req: &Request, resp: Response) -> Result<Response, RouterError>;

    /// 中介層名稱（用於除錯日誌）
    fn name(&self) -> &str;
}

/// 日誌中介層 — 記錄每次請求與回應
pub struct LoggingMiddleware;

impl Middleware for LoggingMiddleware {
    fn before(&self, req: &Request) -> Result<Option<Response>, RouterError> {
        println!("[LOG] → {} {}", req.method, req.path);
        Ok(None) // 不短路，繼續執行
    }

    fn after(&self, req: &Request, resp: Response) -> Result<Response, RouterError> {
        println!("[LOG] ← {} {} → {}", req.method, req.path, resp.status.0);
        Ok(resp)
    }

    fn name(&self) -> &str {
        "LoggingMiddleware"
    }
}

// ===========================================================================
// Step 4 產出：完整的 Router 實作（含文件生成 prompt 產出的 doc comments）
// ===========================================================================

/// 型別安全的 HTTP 路由分派器
///
/// 使用 `HashMap` 實現 O(1) 路由查找，支援可插拔的中介層鏈。
///
/// # Examples
///
/// ```rust
/// let mut router = Router::new();
/// router.get("/hello", |_req| Ok(Response::ok("Hello, World!")));
/// router.post("/echo", |req| {
///     let body = req.body.as_deref().unwrap_or("(empty)");
///     Ok(Response::ok(body.to_owned()))
/// });
///
/// let req = Request::new(Method::Get, "/hello");
/// let resp = router.dispatch(&req).unwrap();
/// assert_eq!(resp.status, StatusCode::OK);
/// ```
pub struct Router {
    /// 路由表：(Method, Path) → Handler
    routes: HashMap<RouteKey, Handler>,
    /// 已註冊路徑集合（用於判斷 MethodNotAllowed vs NotFound）
    known_paths: std::collections::HashSet<String>,
    /// 中介層鏈（按註冊順序執行）
    middlewares: Vec<Box<dyn Middleware>>,
}

impl Router {
    /// 建立空的路由器
    pub fn new() -> Self {
        Self {
            routes: HashMap::new(),
            known_paths: std::collections::HashSet::new(),
            middlewares: Vec::new(),
        }
    }

    /// 註冊中介層
    ///
    /// 中介層按照註冊順序執行（FIFO），before 正序、after 逆序。
    pub fn use_middleware(&mut self, mw: impl Middleware + 'static) {
        self.middlewares.push(Box::new(mw));
    }

    /// 註冊指定方法與路徑的處理函式
    pub fn route(
        &mut self,
        method: Method,
        path: impl Into<String>,
        handler: impl Fn(&Request) -> Result<Response, RouterError> + Send + Sync + 'static,
    ) {
        let path = path.into();
        self.known_paths.insert(path.clone());
        let key = RouteKey {
            method,
            path,
        };
        self.routes.insert(key, Box::new(handler));
    }

    /// 註冊 GET 路由（便捷方法）
    pub fn get(
        &mut self,
        path: impl Into<String>,
        handler: impl Fn(&Request) -> Result<Response, RouterError> + Send + Sync + 'static,
    ) {
        self.route(Method::Get, path, handler);
    }

    /// 註冊 POST 路由（便捷方法）
    pub fn post(
        &mut self,
        path: impl Into<String>,
        handler: impl Fn(&Request) -> Result<Response, RouterError> + Send + Sync + 'static,
    ) {
        self.route(Method::Post, path, handler);
    }

    /// 分派請求到對應的 handler
    ///
    /// # 處理流程
    /// 1. 依序執行中介層 `before` — 若任一回傳 `Some(Response)` 則短路
    /// 2. 查找並執行路由 handler
    /// 3. 逆序執行中介層 `after`
    ///
    /// # Errors
    /// - `RouterError::NotFound` — 路徑不存在
    /// - `RouterError::MethodNotAllowed` — 路徑存在但方法不符
    /// - `RouterError::HandlerError` — handler 內部錯誤
    pub fn dispatch(&self, req: &Request) -> Result<Response, RouterError> {
        // 階段 1：執行中介層 before（正序）
        for mw in &self.middlewares {
            if let Some(early_response) = mw.before(req)? {
                return Ok(early_response);
            }
        }

        // 階段 2：路由查找與 handler 執行
        let key = RouteKey {
            method: req.method,
            path: req.path.clone(),
        };

        let response = match self.routes.get(&key) {
            Some(handler) => handler(req)?,
            None => {
                // 區分 NotFound 與 MethodNotAllowed
                if self.known_paths.contains(&req.path) {
                    return Err(RouterError::MethodNotAllowed {
                        method: req.method,
                        path: req.path.clone(),
                    });
                }
                return Err(RouterError::NotFound {
                    method: req.method,
                    path: req.path.clone(),
                });
            }
        };

        // 階段 3：執行中介層 after（逆序）
        let mut final_response = response;
        for mw in self.middlewares.iter().rev() {
            final_response = mw.after(req, final_response)?;
        }

        Ok(final_response)
    }

    /// 取得已註冊的路由數量
    pub fn route_count(&self) -> usize {
        self.routes.len()
    }
}

impl Default for Router {
    fn default() -> Self {
        Self::new()
    }
}

// ===========================================================================
// Step 5 產出：測試撰寫
// Prompt：「為 Router 生成單元測試，涵蓋正常分派、NotFound、
//          MethodNotAllowed、中介層鏈、短路回應等場景」
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // --- 輔助函式 ---

    fn test_router() -> Router {
        let mut router = Router::new();
        router.get("/hello", |_| Ok(Response::ok("Hello")));
        router.post("/echo", |req| {
            let body = req.body.as_deref().unwrap_or("(empty)");
            Ok(Response::ok(body.to_owned()))
        });
        router.get("/error", |_| {
            Err(RouterError::HandlerError {
                message: "模擬錯誤".to_owned(),
            })
        });
        router
    }

    // --- 正常路由分派 ---

    #[test]
    fn should_dispatch_get_request() {
        let router = test_router();
        let req = Request::new(Method::Get, "/hello");
        let resp = router.dispatch(&req).unwrap();
        assert_eq!(resp.status, StatusCode::OK);
        assert_eq!(resp.body, "Hello");
    }

    #[test]
    fn should_dispatch_post_with_body() {
        let router = test_router();
        let req = Request::new(Method::Post, "/echo").with_body("你好世界");
        let resp = router.dispatch(&req).unwrap();
        assert_eq!(resp.body, "你好世界");
    }

    // --- 錯誤路徑 ---

    #[test]
    fn should_return_not_found_for_unknown_path() {
        let router = test_router();
        let req = Request::new(Method::Get, "/nonexistent");
        let err = router.dispatch(&req).unwrap_err();
        assert!(matches!(err, RouterError::NotFound { .. }));
    }

    #[test]
    fn should_return_method_not_allowed_for_wrong_method() {
        let router = test_router();
        // /hello 只註冊了 GET，用 POST 存取應回傳 MethodNotAllowed
        let req = Request::new(Method::Post, "/hello");
        let err = router.dispatch(&req).unwrap_err();
        assert!(matches!(err, RouterError::MethodNotAllowed { .. }));
    }

    #[test]
    fn should_propagate_handler_error() {
        let router = test_router();
        let req = Request::new(Method::Get, "/error");
        let err = router.dispatch(&req).unwrap_err();
        assert!(matches!(err, RouterError::HandlerError { .. }));
    }

    // --- 中介層測試 ---

    /// 計數中介層（用於驗證執行順序）
    struct TrackingMiddleware {
        name: String,
    }

    impl Middleware for TrackingMiddleware {
        fn before(&self, _req: &Request) -> Result<Option<Response>, RouterError> {
            // 在實際測試中記錄呼叫順序
            Ok(None)
        }

        fn after(&self, _req: &Request, mut resp: Response) -> Result<Response, RouterError> {
            // 在回應 body 後附加中介層名稱，用來驗證執行順序
            resp.body.push_str(&format!(" [{}-after]", self.name));
            Ok(resp)
        }

        fn name(&self) -> &str {
            &self.name
        }
    }

    #[test]
    fn should_execute_middleware_after_in_reverse_order() {
        let mut router = Router::new();
        router.use_middleware(TrackingMiddleware {
            name: "A".to_owned(),
        });
        router.use_middleware(TrackingMiddleware {
            name: "B".to_owned(),
        });
        router.get("/test", |_| Ok(Response::ok("OK")));

        let req = Request::new(Method::Get, "/test");
        let resp = router.dispatch(&req).unwrap();
        // after 逆序執行：先 B-after 再 A-after
        assert_eq!(resp.body, "OK [B-after] [A-after]");
    }

    /// 短路中介層（模擬認證失敗直接回應）
    struct AuthMiddleware {
        required_token: String,
    }

    impl Middleware for AuthMiddleware {
        fn before(&self, req: &Request) -> Result<Option<Response>, RouterError> {
            match req.headers.get("Authorization") {
                Some(token) if token == &self.required_token => Ok(None),
                _ => Ok(Some(Response::new(
                    StatusCode(401),
                    "Unauthorized",
                ))),
            }
        }

        fn after(&self, _req: &Request, resp: Response) -> Result<Response, RouterError> {
            Ok(resp)
        }

        fn name(&self) -> &str {
            "AuthMiddleware"
        }
    }

    #[test]
    fn should_short_circuit_on_auth_failure() {
        let mut router = Router::new();
        router.use_middleware(AuthMiddleware {
            required_token: "Bearer secret".to_owned(),
        });
        router.get("/protected", |_| Ok(Response::ok("Secret Data")));

        // 無 token → 短路回應 401
        let req = Request::new(Method::Get, "/protected");
        let resp = router.dispatch(&req).unwrap();
        assert_eq!(resp.status.0, 401);
    }

    #[test]
    fn should_pass_with_valid_token() {
        let mut router = Router::new();
        router.use_middleware(AuthMiddleware {
            required_token: "Bearer secret".to_owned(),
        });
        router.get("/protected", |_| Ok(Response::ok("Secret Data")));

        let req = Request::new(Method::Get, "/protected")
            .with_header("Authorization", "Bearer secret");
        let resp = router.dispatch(&req).unwrap();
        assert_eq!(resp.status, StatusCode::OK);
        assert_eq!(resp.body, "Secret Data");
    }

    // --- 空路由器 ---

    #[test]
    fn should_return_not_found_on_empty_router() {
        let router = Router::new();
        let req = Request::new(Method::Get, "/anything");
        let err = router.dispatch(&req).unwrap_err();
        assert!(matches!(err, RouterError::NotFound { .. }));
    }

    // --- Route count ---

    #[test]
    fn should_track_route_count() {
        let router = test_router();
        assert_eq!(router.route_count(), 3); // GET /hello, POST /echo, GET /error
    }
}

// ===========================================================================
// Step 6 審查結果：
// 🔴 CRITICAL：無（所有錯誤路徑已處理）
// 🟡 WARNING：Handler 型別使用 Box<dyn Fn>，若需 async 應改為 Pin<Box<dyn Future>>
// 🔵 SUGGESTION：可加入路徑參數支援（如 /users/:id），為下一輪 prompt chain 的任務
// ===========================================================================

fn main() {
    // 展示完整的多步驟 prompt chain 產出
    let mut router = Router::new();

    // 加入中介層
    router.use_middleware(LoggingMiddleware);

    // 註冊路由
    router.get("/", |_| Ok(Response::ok("歡迎使用 Rust Router")));
    router.get("/health", |_| Ok(Response::ok(r#"{"status":"ok"}"#)));
    router.post("/echo", |req| {
        let body = req.body.as_deref().unwrap_or("(空)");
        Ok(Response::new(StatusCode::OK, body.to_owned()))
    });

    println!("已註冊 {} 條路由\n", router.route_count());

    // 模擬請求
    let requests = vec![
        Request::new(Method::Get, "/"),
        Request::new(Method::Get, "/health"),
        Request::new(Method::Post, "/echo").with_body("Hello from prompt chain!"),
        Request::new(Method::Delete, "/"), // 會觸發 MethodNotAllowed
        Request::new(Method::Get, "/404"), // 會觸發 NotFound
    ];

    for req in &requests {
        println!("--- {} {} ---", req.method, req.path);
        match router.dispatch(req) {
            Ok(resp) => println!("  回應 [{}]: {}\n", resp.status.0, resp.body),
            Err(e) => println!("  錯誤：{e}\n"),
        }
    }
}
