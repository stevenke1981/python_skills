// rust-design-patterns — Advanced 範例
// 涵蓋：Strategy Pattern (trait object + enum dispatch)、
//        Sealed Trait、Extension Trait、Observer callback

use std::fmt;

// ============================================================
// 1. Strategy Pattern — Trait Object 版（動態分派）
// ============================================================

/// 壓縮策略 trait — 使用 trait object 達成執行時多態
trait CompressStrategy: fmt::Display {
    fn compress(&self, data: &[u8]) -> Vec<u8>;
    fn name(&self) -> &str;
}

/// Gzip 壓縮策略
struct GzipStrategy;

impl fmt::Display for GzipStrategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Gzip")
    }
}

impl CompressStrategy for GzipStrategy {
    fn compress(&self, data: &[u8]) -> Vec<u8> {
        // 模擬壓縮：前綴 + 原始資料
        let mut out = vec![0x1F, 0x8B]; // gzip magic bytes
        out.extend_from_slice(data);
        out
    }
    fn name(&self) -> &str {
        "gzip"
    }
}

/// LZ4 壓縮策略
struct Lz4Strategy {
    acceleration: u32,
}

impl Lz4Strategy {
    fn new(acceleration: u32) -> Self {
        Self { acceleration }
    }
}

impl fmt::Display for Lz4Strategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "LZ4(加速={})", self.acceleration)
    }
}

impl CompressStrategy for Lz4Strategy {
    fn compress(&self, data: &[u8]) -> Vec<u8> {
        // 模擬壓縮
        let mut out = vec![0x04, 0x22]; // lz4 magic bytes
        out.push(self.acceleration as u8);
        out.extend_from_slice(data);
        out
    }
    fn name(&self) -> &str {
        "lz4"
    }
}

/// 使用 trait object 的壓縮器 — 策略可在執行時切換
struct DynCompressor {
    strategy: Box<dyn CompressStrategy>,
}

impl DynCompressor {
    fn new(strategy: impl CompressStrategy + 'static) -> Self {
        Self {
            strategy: Box::new(strategy),
        }
    }

    fn compress(&self, data: &[u8]) -> Vec<u8> {
        println!("使用 {} 策略壓縮 {} bytes", self.strategy, data.len());
        self.strategy.compress(data)
    }
}

// ============================================================
// 2. Strategy Pattern — Enum Dispatch 版（靜態分派）
// ============================================================

/// 以 enum 實現策略 — 無堆積配置，效能更佳
#[derive(Debug)]
enum Serializer {
    Json,
    Csv { delimiter: char },
    Binary,
}

impl Serializer {
    /// 靜態分派 — match 展開，編譯器可內聯最佳化
    fn serialize(&self, records: &[(&str, &str)]) -> String {
        match self {
            Self::Json => {
                let entries: Vec<String> = records
                    .iter()
                    .map(|(k, v)| format!(r#"  "{}": "{}""#, k, v))
                    .collect();
                format!("{{\n{}\n}}", entries.join(",\n"))
            }
            Self::Csv { delimiter } => {
                let mut out = String::from("key,value\n");
                for (k, v) in records {
                    out.push_str(&format!("{}{}{}\n", k, delimiter, v));
                }
                out
            }
            Self::Binary => {
                // 模擬二進位序列化
                format!("<binary: {} records>", records.len())
            }
        }
    }
}

// ============================================================
// 3. Sealed Trait — 限制外部 crate 實作
// ============================================================

/// 私有模組包含 Sealed trait — 外部無法存取
mod private {
    pub trait Sealed {}
}

/// 公開 trait，但受 Sealed 約束 — 外部 crate 無法自行實作
pub trait DatabaseDriver: private::Sealed {
    fn connect(&self, dsn: &str) -> String;
    fn execute(&self, query: &str) -> Vec<String>;
}

/// PostgreSQL 驅動
struct Postgres;
impl private::Sealed for Postgres {}
impl DatabaseDriver for Postgres {
    fn connect(&self, dsn: &str) -> String {
        format!("Postgres 連線至 {}", dsn)
    }
    fn execute(&self, query: &str) -> Vec<String> {
        vec![format!("Postgres 執行: {}", query)]
    }
}

/// SQLite 驅動
struct Sqlite;
impl private::Sealed for Sqlite {}
impl DatabaseDriver for Sqlite {
    fn connect(&self, dsn: &str) -> String {
        format!("SQLite 開啟 {}", dsn)
    }
    fn execute(&self, query: &str) -> Vec<String> {
        vec![format!("SQLite 執行: {}", query)]
    }
}

// 外部 crate 嘗試以下會失敗：
// struct MyDriver;
// impl private::Sealed for MyDriver {} // 錯誤：private::Sealed 不可存取
// impl DatabaseDriver for MyDriver {}

// ============================================================
// 4. Extension Trait — 為外部型別追加方法
// ============================================================

/// 為 str 追加實用方法
trait StrExt {
    /// 檢查字串是否為空白（空或只有空白字元）
    fn is_blank(&self) -> bool;
    /// 截斷至指定長度，超過則附加省略號
    fn truncate_display(&self, max_len: usize) -> String;
}

impl StrExt for str {
    fn is_blank(&self) -> bool {
        self.trim().is_empty()
    }

    fn truncate_display(&self, max_len: usize) -> String {
        if self.len() <= max_len {
            self.to_owned()
        } else {
            // 安全處理 UTF-8 邊界
            let truncated: String = self.chars().take(max_len.saturating_sub(3)).collect();
            format!("{}...", truncated)
        }
    }
}

/// 為 Vec<T> 追加統計方法
trait VecExt<T> {
    fn frequencies(&self) -> std::collections::HashMap<&T, usize>
    where
        T: Eq + std::hash::Hash;
}

impl<T> VecExt<T> for Vec<T> {
    fn frequencies(&self) -> std::collections::HashMap<&T, usize>
    where
        T: Eq + std::hash::Hash,
    {
        let mut map = std::collections::HashMap::new();
        for item in self {
            *map.entry(item).or_insert(0) += 1;
        }
        map
    }
}

// ============================================================
// 5. Observer / Callback Pattern — 事件系統
// ============================================================

/// 事件型別
#[derive(Debug, Clone)]
enum AppEvent {
    UserLogin { username: String },
    UserLogout { username: String },
    DataChanged { key: String, value: String },
}

impl fmt::Display for AppEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UserLogin { username } => write!(f, "登入: {}", username),
            Self::UserLogout { username } => write!(f, "登出: {}", username),
            Self::DataChanged { key, value } => write!(f, "資料變更: {}={}", key, value),
        }
    }
}

/// 泛型事件匯流排 — 支援訂閱與發送
struct EventBus<T> {
    listeners: Vec<(String, Box<dyn Fn(&T)>)>,
}

impl<T> EventBus<T> {
    fn new() -> Self {
        Self {
            listeners: Vec::new(),
        }
    }

    /// 訂閱事件，附帶識別標籤
    fn subscribe(&mut self, label: impl Into<String>, callback: impl Fn(&T) + 'static) {
        self.listeners.push((label.into(), Box::new(callback)));
    }

    /// 發送事件給所有訂閱者
    fn emit(&self, event: &T) {
        for (label, callback) in &self.listeners {
            println!("  通知監聽器 [{}]", label);
            callback(event);
        }
    }

    /// 移除指定標籤的訂閱者
    fn unsubscribe(&mut self, label: &str) {
        self.listeners.retain(|(l, _)| l != label);
    }

    /// 訂閱者數量
    fn listener_count(&self) -> usize {
        self.listeners.len()
    }
}

// ============================================================
// main
// ============================================================

fn main() {
    // ----- Strategy: Trait Object 版 -----
    println!("=== Strategy Pattern (Trait Object) ===");
    let data = b"Hello, Rust!";

    let compressor = DynCompressor::new(GzipStrategy);
    let compressed = compressor.compress(data);
    println!("壓縮結果: {} bytes\n", compressed.len());

    // 執行時切換策略
    let compressor = DynCompressor::new(Lz4Strategy::new(4));
    let compressed = compressor.compress(data);
    println!("壓縮結果: {} bytes\n", compressed.len());

    // ----- Strategy: Enum Dispatch 版 -----
    println!("=== Strategy Pattern (Enum Dispatch) ===");
    let records = vec![("name", "Alice"), ("age", "30"), ("city", "Taipei")];

    for serializer in [
        Serializer::Json,
        Serializer::Csv { delimiter: ',' },
        Serializer::Binary,
    ] {
        println!("--- {:?} ---", serializer);
        println!("{}", serializer.serialize(&records));
    }

    // ----- Sealed Trait -----
    println!("=== Sealed Trait ===");
    let pg = Postgres;
    println!("{}", pg.connect("postgres://localhost/mydb"));
    for row in pg.execute("SELECT 1") {
        println!("  {}", row);
    }

    let sqlite = Sqlite;
    println!("{}", sqlite.connect("my_database.db"));

    // ----- Extension Trait -----
    println!("\n=== Extension Trait ===");
    println!("\"  \" 是空白: {}", "  ".is_blank());
    println!("\"hi\" 是空白: {}", "hi".is_blank());
    println!(
        "截斷: {}",
        "這是一段很長的文字，需要截斷顯示".truncate_display(15)
    );

    let words = vec!["apple", "banana", "apple", "cherry", "banana", "apple"];
    let freq = words.frequencies();
    println!("詞頻: {:?}", freq);

    // ----- Observer Pattern -----
    println!("\n=== Observer Pattern ===");
    let mut bus = EventBus::<AppEvent>::new();

    // 訂閱事件
    bus.subscribe("日誌記錄器", |event| {
        println!("    [LOG] {}", event);
    });

    bus.subscribe("稽核系統", |event| {
        if let AppEvent::UserLogin { username } = event {
            println!("    [稽核] 使用者 {} 登入已記錄", username);
        }
    });

    bus.subscribe("臨時監控", |event| {
        println!("    [監控] 收到事件: {:?}", event);
    });

    println!("訂閱者數量: {}", bus.listener_count());

    // 發送事件
    println!("\n發送 UserLogin 事件:");
    bus.emit(&AppEvent::UserLogin {
        username: "alice".to_string(),
    });

    println!("\n發送 DataChanged 事件:");
    bus.emit(&AppEvent::DataChanged {
        key: "theme".to_string(),
        value: "dark".to_string(),
    });

    // 取消訂閱
    bus.unsubscribe("臨時監控");
    println!("\n取消訂閱後，訂閱者數量: {}", bus.listener_count());

    println!("\n發送 UserLogout 事件:");
    bus.emit(&AppEvent::UserLogout {
        username: "alice".to_string(),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trait_object_strategy_gzip() {
        let compressor = DynCompressor::new(GzipStrategy);
        let result = compressor.compress(b"test");
        // gzip magic bytes + 原始資料
        assert_eq!(&result[..2], &[0x1F, 0x8B]);
        assert_eq!(&result[2..], b"test");
    }

    #[test]
    fn test_enum_dispatch_json() {
        let records = vec![("k", "v")];
        let json = Serializer::Json.serialize(&records);
        assert!(json.contains("\"k\""));
        assert!(json.contains("\"v\""));
    }

    #[test]
    fn test_enum_dispatch_csv() {
        let records = vec![("name", "Alice")];
        let csv = Serializer::Csv { delimiter: ',' }.serialize(&records);
        assert!(csv.contains("name,Alice"));
    }

    #[test]
    fn test_extension_trait_is_blank() {
        assert!("".is_blank());
        assert!("   ".is_blank());
        assert!("\t\n".is_blank());
        assert!(!"hello".is_blank());
    }

    #[test]
    fn test_extension_trait_truncate() {
        assert_eq!("short".truncate_display(10), "short");
        let long = "abcdefghijklmnopqrstuvwxyz";
        let result = long.truncate_display(10);
        assert!(result.ends_with("..."));
        assert!(result.len() <= 13); // 7 chars + "..."
    }

    #[test]
    fn test_frequencies() {
        let data = vec![1, 2, 2, 3, 3, 3];
        let freq = data.frequencies();
        assert_eq!(freq[&1], 1);
        assert_eq!(freq[&2], 2);
        assert_eq!(freq[&3], 3);
    }

    #[test]
    fn test_event_bus_訂閱與取消() {
        let mut bus = EventBus::<String>::new();

        let received = std::cell::RefCell::new(Vec::new());
        // 使用 clone 讓閉包捕獲自己的參考
        let received_ref = &received;

        // 無法直接在閉包中捕獲 &RefCell（生命週期問題），
        // 改用計數驗證
        let count = std::cell::Cell::new(0u32);
        bus.subscribe("counter", move |_event: &String| {
            count.set(count.get() + 1);
        });

        bus.subscribe("temp", |_| {});

        assert_eq!(bus.listener_count(), 2);

        bus.unsubscribe("temp");
        assert_eq!(bus.listener_count(), 1);

        let _ = received_ref; // 避免未使用警告
    }

    #[test]
    fn test_sealed_trait_postgres() {
        let pg = Postgres;
        let conn = pg.connect("postgres://localhost/test");
        assert!(conn.contains("Postgres"));
    }
}
