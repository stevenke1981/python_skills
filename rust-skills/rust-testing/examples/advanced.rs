// rust-testing / examples / advanced.rs
// 進階測試範例：async 測試、rstest 參數化 / fixtures、整合測試策略

// ============================================================
// 相依 crate（需在 Cargo.toml [dev-dependencies] 中加入）
// tokio = { version = "1", features = ["macros", "rt-multi-thread", "time"] }
// rstest = "0.23"
// mockall = "0.13"
// ============================================================

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

// ============================================================
// Part 1: Async 測試 — tokio::test
// ============================================================

/// 模擬的非同步 HTTP 客戶端（用於展示 async 測試模式）
pub struct HttpClient;

impl HttpClient {
    /// 模擬 GET 請求
    pub async fn get(&self, url: &str) -> Result<String, String> {
        if url.is_empty() {
            return Err("URL 不可為空".into());
        }
        if !url.starts_with("http") {
            return Err(format!("無效的 URL 格式: {url}"));
        }
        // 模擬網路延遲
        tokio::time::sleep(tokio::time::Duration::from_millis(5)).await;
        Ok(format!("{{\"status\": \"ok\", \"url\": \"{url}\"}}"))
    }
}

/// 非同步快取服務——展示共享狀態的 async 測試
pub struct AsyncCache {
    store: Arc<Mutex<HashMap<String, String>>>,
}

impl AsyncCache {
    pub fn new() -> Self {
        Self {
            store: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn get(&self, key: &str) -> Option<String> {
        let guard = self.store.lock().await;
        guard.get(key).cloned()
    }

    pub async fn set(&self, key: String, value: String) {
        let mut guard = self.store.lock().await;
        guard.insert(key, value);
    }

    pub async fn len(&self) -> usize {
        let guard = self.store.lock().await;
        guard.len()
    }
}

#[cfg(test)]
mod async_tests {
    use super::*;

    // 基本 async 測試——用 #[tokio::test] 取代手動建 runtime
    #[tokio::test]
    async fn test_http_get_success() {
        let client = HttpClient;
        let body = client.get("https://api.example.com/data").await.unwrap();
        assert!(body.contains("status"));
        assert!(body.contains("example.com"));
    }

    #[tokio::test]
    async fn test_http_get_empty_url() {
        let client = HttpClient;
        let err = client.get("").await.unwrap_err();
        assert_eq!(err, "URL 不可為空");
    }

    #[tokio::test]
    async fn test_http_get_invalid_url() {
        let client = HttpClient;
        let err = client.get("ftp://invalid").await.unwrap_err();
        assert!(err.contains("無效的 URL 格式"));
    }

    // 測試共享狀態的 async 操作
    #[tokio::test]
    async fn test_cache_set_and_get() {
        let cache = AsyncCache::new();
        cache.set("key1".into(), "value1".into()).await;

        let val = cache.get("key1").await;
        assert_eq!(val, Some("value1".into()));
    }

    #[tokio::test]
    async fn test_cache_missing_key() {
        let cache = AsyncCache::new();
        let val = cache.get("nonexistent").await;
        assert_eq!(val, None);
    }

    // 並行寫入測試——驗證 Mutex 正確保護共享狀態
    #[tokio::test]
    async fn test_cache_concurrent_writes() {
        let cache = Arc::new(AsyncCache::new());
        let mut handles = vec![];

        // 啟動 100 個並行寫入任務
        for i in 0..100 {
            let cache_clone = Arc::clone(&cache);
            handles.push(tokio::spawn(async move {
                cache_clone
                    .set(format!("k{i}"), format!("v{i}"))
                    .await;
            }));
        }

        // 等待所有任務完成
        for h in handles {
            h.await.unwrap();
        }

        // 確認全部 100 筆寫入成功
        assert_eq!(cache.len().await, 100);
    }

    // 帶 timeout 的 async 測試
    #[tokio::test]
    async fn test_with_timeout() {
        let result = tokio::time::timeout(
            tokio::time::Duration::from_secs(1),
            async {
                let client = HttpClient;
                client.get("https://api.example.com").await
            },
        )
        .await;

        // timeout 未觸發，取得內層結果
        let body = result.expect("不應超時").expect("請求應成功");
        assert!(body.contains("ok"));
    }
}

// ============================================================
// Part 2: rstest — 參數化測試與 Fixtures
// ============================================================

use rstest::rstest;

/// 費氏數列（用於參數化測試展示）
pub fn fibonacci(n: u32) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => {
            let (mut a, mut b) = (0u64, 1u64);
            for _ in 2..=n {
                let next = a.saturating_add(b);
                a = b;
                b = next;
            }
            b
        }
    }
}

/// 字串修剪器（用於 fixture 展示）
pub fn trim_and_lower(s: &str) -> String {
    s.trim().to_lowercase()
}

#[cfg(test)]
mod rstest_tests {
    use super::*;

    // 參數化測試——用 #[case] 列舉多組輸入/預期
    #[rstest]
    #[case(0, 0)]
    #[case(1, 1)]
    #[case(2, 1)]
    #[case(5, 5)]
    #[case(10, 55)]
    #[case(20, 6765)]
    fn test_fibonacci(#[case] input: u32, #[case] expected: u64) {
        assert_eq!(fibonacci(input), expected);
    }

    // 使用 #[values] 進行矩陣組合測試
    #[rstest]
    fn test_trim_and_lower(
        #[values("  Hello  ", "HELLO", " hello", "Hello\n")] input: &str,
    ) {
        let result = trim_and_lower(input);
        assert_eq!(result, "hello");
    }

    // rstest fixture——建立共用的測試前置狀態
    #[rstest::fixture]
    fn sample_cache() -> AsyncCache {
        AsyncCache::new()
    }

    // async fixture 搭配 tokio
    #[rstest]
    #[tokio::test]
    async fn test_fixture_cache_empty(sample_cache: AsyncCache) {
        // fixture 提供的 cache 應為空
        assert_eq!(sample_cache.len().await, 0);
    }
}

// ============================================================
// Part 3: 整合測試策略（設計模式說明）
// ============================================================

// 整合測試應放在 tests/ 目錄，以下為結構說明：
//
// tests/
// ├── api_tests.rs               ← 測試公開 API 的端對端行為
// ├── common/
// │   └── mod.rs                 ← 共用 helper（不會被當獨立測試）
// └── concurrency/
//     ├── main.rs                ← 多檔整合測試入口
//     └── stress_test.rs         ← 壓力測試子模組
//
// 在 tests/common/mod.rs 中定義 setup/teardown：
//
// ```rust
// pub struct TestEnv { /* ... */ }
//
// impl TestEnv {
//     pub fn new() -> Self { /* 初始化測試環境 */ }
// }
//
// impl Drop for TestEnv {
//     fn drop(&mut self) { /* 清理測試資源 */ }
// }
// ```
//
// 在整合測試中使用：
//
// ```rust
// mod common;
//
// #[test]
// fn test_full_workflow() {
//     let env = common::TestEnv::new();
//     // RAII 模式：env 離開作用域時自動清理
// }
// ```

// ============================================================
// Part 4: 自訂 Test Helper Trait（用於表達力更強的斷言）
// ============================================================

/// 自訂斷言 trait，讓測試程式碼更具語意
trait ResultAssertions<T, E> {
    fn assert_ok(self) -> T;
    fn assert_err(self) -> E;
    fn assert_err_contains(self, substring: &str)
    where
        E: std::fmt::Display;
}

impl<T: std::fmt::Debug, E: std::fmt::Debug + std::fmt::Display> ResultAssertions<T, E>
    for Result<T, E>
{
    fn assert_ok(self) -> T {
        match self {
            Ok(v) => v,
            Err(e) => panic!("預期 Ok，實際為 Err({e:?})"),
        }
    }

    fn assert_err(self) -> E {
        match self {
            Ok(v) => panic!("預期 Err，實際為 Ok({v:?})"),
            Err(e) => e,
        }
    }

    fn assert_err_contains(self, substring: &str)
    where
        E: std::fmt::Display,
    {
        match self {
            Ok(v) => panic!("預期 Err 含 '{substring}'，實際為 Ok({v:?})"),
            Err(e) => {
                let msg = e.to_string();
                assert!(
                    msg.contains(substring),
                    "錯誤訊息 '{msg}' 未包含 '{substring}'"
                );
            }
        }
    }
}

#[cfg(test)]
mod custom_assertion_tests {
    use super::*;

    #[test]
    fn test_custom_assert_ok() {
        let result: Result<i32, String> = Ok(42);
        let val = result.assert_ok();
        assert_eq!(val, 42);
    }

    #[test]
    fn test_custom_assert_err_contains() {
        let result: Result<i32, String> = Err("連線逾時: timeout after 30s".into());
        result.assert_err_contains("timeout");
    }
}

fn main() {
    println!("請用 cargo test 執行測試");
}
