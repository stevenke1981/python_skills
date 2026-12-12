// rust-design-patterns — Basic 範例
// 涵蓋：Newtype Pattern、From/Into 轉換、Builder Pattern（基礎版）

use std::fmt;

// ============================================================
// 1. Newtype Pattern + From/Into
// ============================================================

/// 使用者 ID — 防止與其他 u64 型別混用
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct UserId(u64);

/// 訂單 ID — 同為 u64 但與 UserId 在編譯期不可互換
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct OrderId(u64);

// 實作 From<u64>，自動獲得 Into<UserId> for u64
impl From<u64> for UserId {
    fn from(id: u64) -> Self {
        UserId(id)
    }
}

impl From<u64> for OrderId {
    fn from(id: u64) -> Self {
        OrderId(id)
    }
}

// 為 Newtype 實作 Display
impl fmt::Display for UserId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "User#{}", self.0)
    }
}

impl fmt::Display for OrderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Order#{}", self.0)
    }
}

/// 型別安全的查詢函式 — 簽名明確表達只接受 UserId
fn find_user_orders(user_id: UserId) -> Vec<OrderId> {
    println!("查詢 {} 的訂單", user_id);
    // 模擬回傳
    vec![OrderId(1001), OrderId(1002)]
}

// ============================================================
// 2. Builder Pattern（基礎版，非 Typestate）
// ============================================================

/// 應用程式設定
#[derive(Debug)]
struct AppConfig {
    host: String,
    port: u16,
    max_connections: u32,
    timeout_secs: u64,
    verbose: bool,
}

/// AppConfig 的 Builder — 鏈式建構，提供預設值
struct AppConfigBuilder {
    host: String,
    port: u16,
    max_connections: u32,
    timeout_secs: u64,
    verbose: bool,
}

impl AppConfigBuilder {
    /// 建立 builder，host 為必要參數
    fn new(host: impl Into<String>) -> Self {
        Self {
            host: host.into(),
            port: 8080,           // 預設值
            max_connections: 100, // 預設值
            timeout_secs: 30,     // 預設值
            verbose: false,       // 預設值
        }
    }

    /// 設定 port（鏈式呼叫，消耗 self 再返回）
    fn port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }

    /// 設定最大連線數
    fn max_connections(mut self, n: u32) -> Self {
        self.max_connections = n;
        self
    }

    /// 設定逾時秒數
    fn timeout_secs(mut self, secs: u64) -> Self {
        self.timeout_secs = secs;
        self
    }

    /// 設定詳細輸出
    fn verbose(mut self, v: bool) -> Self {
        self.verbose = v;
        self
    }

    /// 消耗 builder 建立最終設定
    fn build(self) -> AppConfig {
        AppConfig {
            host: self.host,
            port: self.port,
            max_connections: self.max_connections,
            timeout_secs: self.timeout_secs,
            verbose: self.verbose,
        }
    }
}

// ============================================================
// 3. 結合使用
// ============================================================

fn main() {
    // ----- Newtype + From/Into -----
    let user: UserId = 42u64.into();     // 使用 Into 轉換
    let order = OrderId::from(1001);     // 使用 From 轉換

    println!("使用者: {}", user);
    println!("訂單:   {}", order);

    // 編譯期型別安全 — 以下會編譯錯誤：
    // find_user_orders(order); // 錯誤：expected UserId, found OrderId

    let orders = find_user_orders(user);
    println!("找到 {} 筆訂單: {:?}", orders.len(), orders);

    // 需要取出內部值時使用 .0
    let raw_id: u64 = user.0;
    println!("原始 ID 值: {}", raw_id);

    // ----- Builder Pattern -----
    let config = AppConfigBuilder::new("localhost")
        .port(3000)
        .max_connections(200)
        .verbose(true)
        .build();

    println!("\n應用程式設定: {:#?}", config);

    // 只設定部分欄位，其餘使用預設值
    let default_config = AppConfigBuilder::new("0.0.0.0")
        .build();

    println!("預設設定: {:#?}", default_config);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_newtype_型別安全() {
        let user = UserId::from(1);
        let order = OrderId::from(1);
        // 即使內部值相同，型別不同
        // 以下無法編譯：assert_eq!(user, order);
        assert_eq!(user.0, order.0); // 只能比較內部值
    }

    #[test]
    fn test_from_into_轉換() {
        let user: UserId = 99u64.into();
        assert_eq!(user.0, 99);

        let order = OrderId::from(50);
        assert_eq!(order.0, 50);
    }

    #[test]
    fn test_builder_預設值() {
        let config = AppConfigBuilder::new("test-host").build();
        assert_eq!(config.host, "test-host");
        assert_eq!(config.port, 8080);
        assert_eq!(config.max_connections, 100);
        assert!(!config.verbose);
    }

    #[test]
    fn test_builder_自訂值() {
        let config = AppConfigBuilder::new("prod")
            .port(443)
            .max_connections(5000)
            .timeout_secs(60)
            .verbose(true)
            .build();

        assert_eq!(config.port, 443);
        assert_eq!(config.max_connections, 5000);
        assert_eq!(config.timeout_secs, 60);
        assert!(config.verbose);
    }
}
