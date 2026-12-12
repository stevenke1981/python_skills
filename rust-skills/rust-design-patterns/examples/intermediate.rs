// rust-design-patterns — Intermediate 範例
// 涵蓋：Typestate Builder、RAII Guard、Interior Mutability (RefCell)

use std::cell::RefCell;
use std::collections::HashMap;
use std::marker::PhantomData;
use std::time::Instant;

// ============================================================
// 1. Typestate Builder — 編譯期強制必填欄位
// ============================================================

// 零大小型別（ZST）代表建構階段
struct NoUrl;
struct HasUrl;
struct NoMethod;
struct HasMethod;

/// HTTP 請求建構器 — 泛型參數追蹤 url 與 method 是否已設定
struct RequestBuilder<U, M> {
    url: Option<String>,
    method: Option<String>,
    headers: Vec<(String, String)>,
    body: Option<String>,
    _url_state: PhantomData<U>,
    _method_state: PhantomData<M>,
}

/// 最終建構出的 HTTP 請求
#[derive(Debug)]
struct HttpRequest {
    url: String,
    method: String,
    headers: Vec<(String, String)>,
    body: Option<String>,
}

impl RequestBuilder<NoUrl, NoMethod> {
    /// 建立新的空白 builder
    fn new() -> Self {
        Self {
            url: None,
            method: None,
            headers: Vec::new(),
            body: None,
            _url_state: PhantomData,
            _method_state: PhantomData,
        }
    }
}

// url() 方法只在尚未設定 URL 時可用 — 狀態從 NoUrl 轉移到 HasUrl
impl<M> RequestBuilder<NoUrl, M> {
    fn url(self, url: impl Into<String>) -> RequestBuilder<HasUrl, M> {
        RequestBuilder {
            url: Some(url.into()),
            method: self.method,
            headers: self.headers,
            body: self.body,
            _url_state: PhantomData,
            _method_state: PhantomData,
        }
    }
}

// method() 方法只在尚未設定 method 時可用
impl<U> RequestBuilder<U, NoMethod> {
    fn method(self, method: impl Into<String>) -> RequestBuilder<U, HasMethod> {
        RequestBuilder {
            url: self.url,
            method: Some(method.into()),
            headers: self.headers,
            body: self.body,
            _url_state: PhantomData,
            _method_state: PhantomData,
        }
    }
}

// headers 與 body 在任何狀態下都可設定
impl<U, M> RequestBuilder<U, M> {
    fn header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((key.into(), value.into()));
        self
    }

    fn body(mut self, body: impl Into<String>) -> Self {
        self.body = Some(body.into());
        self
    }
}

// build() 只在 URL 與 method 都已設定時才可呼叫
impl RequestBuilder<HasUrl, HasMethod> {
    fn build(self) -> HttpRequest {
        HttpRequest {
            url: self.url.expect("url 已由 typestate 保證存在"),
            method: self.method.expect("method 已由 typestate 保證存在"),
            headers: self.headers,
            body: self.body,
        }
    }
}

// ============================================================
// 2. RAII Guard — 自動計時與資源管理
// ============================================================

/// 計時 guard — 建立時開始計時，離開作用域時印出經過時間
struct TimerGuard {
    label: String,
    start: Instant,
}

impl TimerGuard {
    fn new(label: impl Into<String>) -> Self {
        let label = label.into();
        println!("[計時開始] {}", label);
        Self {
            label,
            start: Instant::now(),
        }
    }
}

impl Drop for TimerGuard {
    fn drop(&mut self) {
        let elapsed = self.start.elapsed();
        println!("[計時結束] {} — 耗時 {:?}", self.label, elapsed);
    }
}

/// 模擬資料庫交易 guard — 離開作用域時自動 rollback（除非已 commit）
struct TransactionGuard {
    committed: bool,
    tx_id: u64,
}

impl TransactionGuard {
    fn begin(tx_id: u64) -> Self {
        println!("交易 #{} 開始", tx_id);
        Self {
            committed: false,
            tx_id,
        }
    }

    /// 標記已提交，Drop 時不會 rollback
    fn commit(mut self) {
        self.committed = true;
        println!("交易 #{} 已提交", self.tx_id);
    }
}

impl Drop for TransactionGuard {
    fn drop(&mut self) {
        if !self.committed {
            println!("交易 #{} 自動回滾（未提交）", self.tx_id);
        }
    }
}

// ============================================================
// 3. Interior Mutability — RefCell 快取模式
// ============================================================

/// 惰性快取 — 透過 &self 提供可變的內部快取
struct LazyCache {
    cache: RefCell<HashMap<String, String>>,
    compute_count: RefCell<u32>,
}

impl LazyCache {
    fn new() -> Self {
        Self {
            cache: RefCell::new(HashMap::new()),
            compute_count: RefCell::new(0),
        }
    }

    /// 使用 &self 但內部可變 — 快取未命中時才計算
    fn get(&self, key: &str) -> String {
        // 先檢查快取（唯讀借用）
        if let Some(value) = self.cache.borrow().get(key) {
            return value.clone();
        }

        // 快取未命中 — 執行計算
        *self.compute_count.borrow_mut() += 1;
        let value = format!("計算結果({})", key.to_uppercase());

        // 寫入快取（可變借用）
        self.cache.borrow_mut().insert(key.to_owned(), value.clone());
        value
    }

    /// 查詢計算次數
    fn compute_count(&self) -> u32 {
        *self.compute_count.borrow()
    }
}

// ============================================================
// main
// ============================================================

fn main() {
    // ----- Typestate Builder -----
    println!("=== Typestate Builder ===");
    let request = RequestBuilder::new()
        .url("https://api.example.com/data")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(r#"{"key": "value"}"#)
        .build();

    println!("請求: {:#?}", request);

    // 以下無法編譯 — 尚未設定 url 與 method 就呼叫 build：
    // let bad = RequestBuilder::new().build(); // 編譯錯誤！

    // 也無法重複設定 url：
    // let bad = RequestBuilder::new().url("a").url("b"); // 編譯錯誤！

    // ----- RAII Guard -----
    println!("\n=== RAII Guard ===");
    {
        let _timer = TimerGuard::new("資料處理");
        // 模擬工作
        let sum: u64 = (0..1_000_000).sum();
        println!("計算結果: {}", sum);
        // _timer 在此自動 drop → 印出耗時
    }

    println!();

    // 交易 guard — 成功路徑
    {
        let tx = TransactionGuard::begin(1);
        println!("執行 SQL 操作...");
        tx.commit(); // 明確提交
    }

    // 交易 guard — 失敗路徑（panic 或提早返回）
    {
        let _tx = TransactionGuard::begin(2);
        println!("執行 SQL 操作...");
        // 模擬錯誤，未呼叫 commit → Drop 自動 rollback
    }

    // ----- Interior Mutability -----
    println!("\n=== Interior Mutability (RefCell 快取) ===");
    let cache = LazyCache::new();

    // 第一次存取 — 觸發計算
    println!("{}", cache.get("hello"));
    println!("{}", cache.get("world"));

    // 第二次存取 — 命中快取
    println!("{}", cache.get("hello"));

    println!("總計算次數: {}", cache.compute_count());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_typestate_builder_建構完整請求() {
        let req = RequestBuilder::new()
            .url("https://example.com")
            .method("GET")
            .header("Accept", "text/html")
            .build();

        assert_eq!(req.url, "https://example.com");
        assert_eq!(req.method, "GET");
        assert_eq!(req.headers.len(), 1);
        assert!(req.body.is_none());
    }

    #[test]
    fn test_raii_transaction_commit() {
        let tx = TransactionGuard::begin(99);
        tx.commit();
        // commit 後 drop 不會 rollback — 由輸出驗證
    }

    #[test]
    fn test_lazy_cache_只計算一次() {
        let cache = LazyCache::new();

        let v1 = cache.get("key");
        let v2 = cache.get("key");

        assert_eq!(v1, v2);
        assert_eq!(cache.compute_count(), 1); // 只計算了一次
    }

    #[test]
    fn test_lazy_cache_不同鍵各計算一次() {
        let cache = LazyCache::new();

        cache.get("a");
        cache.get("b");
        cache.get("a"); // 命中快取
        cache.get("b"); // 命中快取

        assert_eq!(cache.compute_count(), 2);
    }
}
