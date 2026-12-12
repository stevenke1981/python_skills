// =============================================================================
// rust-crate-selection — Basic 範例
// 展示三種典型專案的 Cargo.toml 依賴配置模板
// =============================================================================

// -----------------------------------------------------------------------------
// 範例 1：Web API Server 的 Cargo.toml 依賴
// -----------------------------------------------------------------------------
//
// [package]
// name = "my-web-api"
// version = "0.1.0"
// edition = "2021"
// rust-version = "1.75"               # 設定最低支援 Rust 版本
//
// [dependencies]
// # Web 框架 — axum，tokio 團隊維護，型別安全路由
// axum = "0.8"
//
// # 非同步 runtime — tokio，啟用完整 features 方便開發
// tokio = { version = "1.44", features = ["full"] }
//
// # 序列化 — serde + serde_json，JSON API 必備
// serde = { version = "1.0", features = ["derive"] }
// serde_json = "1.0"
//
// # 資料庫 — sqlx，編譯期 SQL 驗證
// sqlx = { version = "0.8", features = ["runtime-tokio", "postgres", "macros"] }
//
// # 追蹤 — tracing 結構化日誌，適合 async 環境
// tracing = "0.1"
// tracing-subscriber = { version = "0.3", features = ["env-filter"] }
//
// # 錯誤處理 — thiserror 定義庫級錯誤型別
// thiserror = "2.0"
//
// [dev-dependencies]
// # 整合測試用的 HTTP client
// reqwest = { version = "0.12", features = ["json"] }
// tokio = { version = "1.44", features = ["full"] }

// -----------------------------------------------------------------------------
// 範例 2：CLI 工具的 Cargo.toml 依賴
// -----------------------------------------------------------------------------
//
// [package]
// name = "my-cli-tool"
// version = "0.1.0"
// edition = "2021"
//
// [dependencies]
// # 命令列解析 — clap derive 模式，自動生成 --help
// clap = { version = "4.5", features = ["derive"] }
//
// # 設定檔 — serde + toml，讀取 .toml 設定
// serde = { version = "1.0", features = ["derive"] }
// toml = "0.8"
//
// # 錯誤處理 — anyhow，適合 application 的便捷錯誤
// anyhow = "1.0"
//
// # 進度顯示 — indicatif 進度條
// indicatif = "0.17"
//
// # 互動式選單 — dialoguer
// dialoguer = "0.11"
//
// # 日誌 — log + env_logger，輕量簡潔
// log = "0.4"
// env_logger = "0.11"

// -----------------------------------------------------------------------------
// 範例 3：Library Crate 的 Cargo.toml 依賴
// -----------------------------------------------------------------------------
//
// [package]
// name = "my-library"
// version = "0.1.0"
// edition = "2021"
// license = "MIT OR Apache-2.0"      # Rust 社群標準雙授權
// description = "A well-designed Rust library"
// repository = "https://github.com/user/my-library"
//
// [dependencies]
// # 序列化 — serde，library 必備
// serde = { version = "1.0", features = ["derive"] }
//
// # 錯誤型別 — thiserror，為下游提供清晰的錯誤類型
// thiserror = "2.0"
//
// # 日誌 — 只用 log facade，讓 application 決定實作
// log = "0.4"
//
// [dev-dependencies]
// # 屬性測試 — proptest，自動生成測試資料
// proptest = "1.6"
//
// # 基準測試 — criterion，統計基準效能報告
// criterion = { version = "0.5", features = ["html_reports"] }
//
// # Mock — mockall，trait mocking
// mockall = "0.13"
//
// # 用於測試 async 程式碼
// tokio = { version = "1.44", features = ["rt", "macros"] }
//
// [[bench]]
// name = "benchmarks"
// harness = false                     # 使用 criterion 取代內建 bench

// -----------------------------------------------------------------------------
// 示範：用 Rust 程式碼驗證依賴配置結構
// 此處模擬讀取並驗證 Cargo.toml 結構
// -----------------------------------------------------------------------------

use std::collections::HashMap;

/// 表示一個依賴項的配置
#[derive(Debug, Clone)]
struct DependencySpec {
    /// crate 名稱
    name: String,
    /// 版本要求字串
    version: String,
    /// 啟用的 features 列表
    features: Vec<String>,
    /// 是否停用預設 features
    default_features: bool,
}

impl DependencySpec {
    /// 建立簡單版本依賴（version-only）
    fn simple(name: &str, version: &str) -> Self {
        Self {
            name: name.to_string(),
            version: version.to_string(),
            features: Vec::new(),
            default_features: true,
        }
    }

    /// 建立含 features 的依賴
    fn with_features(name: &str, version: &str, features: &[&str]) -> Self {
        Self {
            name: name.to_string(),
            version: version.to_string(),
            features: features.iter().map(|s| s.to_string()).collect(),
            default_features: true,
        }
    }

    /// 產出 Cargo.toml 格式字串
    fn to_toml_value(&self) -> String {
        if self.features.is_empty() && self.default_features {
            // 簡單格式：name = "version"
            format!("\"{}\"", self.version)
        } else {
            // 表格格式：name = { version = "...", features = [...] }
            let mut parts = vec![format!("version = \"{}\"", self.version)];
            if !self.default_features {
                parts.push("default-features = false".to_string());
            }
            if !self.features.is_empty() {
                let feat_str: Vec<String> =
                    self.features.iter().map(|f| format!("\"{}\"", f)).collect();
                parts.push(format!("features = [{}]", feat_str.join(", ")));
            }
            format!("{{ {} }}", parts.join(", "))
        }
    }
}

/// 依領域建立推薦依賴清單
fn build_web_api_deps() -> Vec<DependencySpec> {
    vec![
        DependencySpec::simple("axum", "0.8"),
        DependencySpec::with_features("tokio", "1.44", &["full"]),
        DependencySpec::with_features("serde", "1.0", &["derive"]),
        DependencySpec::simple("serde_json", "1.0"),
        DependencySpec::with_features("sqlx", "0.8", &["runtime-tokio", "postgres", "macros"]),
        DependencySpec::simple("tracing", "0.1"),
        DependencySpec::with_features("tracing-subscriber", "0.3", &["env-filter"]),
        DependencySpec::simple("thiserror", "2.0"),
    ]
}

fn build_cli_deps() -> Vec<DependencySpec> {
    vec![
        DependencySpec::with_features("clap", "4.5", &["derive"]),
        DependencySpec::with_features("serde", "1.0", &["derive"]),
        DependencySpec::simple("toml", "0.8"),
        DependencySpec::simple("anyhow", "1.0"),
        DependencySpec::simple("indicatif", "0.17"),
        DependencySpec::simple("dialoguer", "0.11"),
        DependencySpec::simple("log", "0.4"),
        DependencySpec::simple("env_logger", "0.11"),
    ]
}

fn main() {
    // 打印 Web API 依賴模板
    println!("=== Web API Server 依賴 ===");
    for dep in build_web_api_deps() {
        println!("{} = {}", dep.name, dep.to_toml_value());
    }

    println!();

    // 打印 CLI 工具依賴模板
    println!("=== CLI Tool 依賴 ===");
    for dep in build_cli_deps() {
        println!("{} = {}", dep.name, dep.to_toml_value());
    }

    // 驗證所有依賴名稱不重複
    let all_deps: Vec<DependencySpec> =
        build_web_api_deps().into_iter().chain(build_cli_deps()).collect();
    let mut seen: HashMap<String, u32> = HashMap::new();
    for dep in &all_deps {
        *seen.entry(dep.name.clone()).or_insert(0) += 1;
    }

    println!("\n=== 依賴出現次數統計 ===");
    let mut sorted: Vec<_> = seen.iter().collect();
    sorted.sort_by_key(|(name, _)| name.clone());
    for (name, count) in sorted {
        println!("{name}: {count} 次");
    }
}
