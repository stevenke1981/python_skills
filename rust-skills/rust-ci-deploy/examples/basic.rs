// ============================================================================
// rust-ci-deploy — Basic 範例
// 最小 GitHub Actions Workflow：build + test + clippy
// ============================================================================
//
// 此檔案以字串常量方式內嵌 CI 設定模板，供 AI Agent 參考與生成。
// 執行 `cargo run --example basic` 可印出完整 YAML 內容。

/// 最小可用的 GitHub Actions CI workflow
/// 包含：格式檢查、Clippy lint、建置、測試
const GITHUB_ACTIONS_BASIC: &str = r#"
# .github/workflows/ci.yml
# 最小 Rust CI — 適用於大多數 Rust 專案
name: CI

on:
  push:
    branches: [main]
  pull_request:
    branches: [main]

env:
  CARGO_TERM_COLOR: always
  # 將所有 warnings 視為錯誤
  RUSTFLAGS: "-Dwarnings"

jobs:
  ci:
    runs-on: ubuntu-latest
    steps:
      # 檢出程式碼
      - uses: actions/checkout@v4

      # 安裝 Rust stable 工具鏈（含 rustfmt + clippy）
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy

      # 啟用 Rust 專用快取（加速後續建置）
      - uses: Swatinem/rust-cache@v2

      # 步驟 1：格式檢查（最快失敗）
      - name: Check formatting
        run: cargo fmt --all --check

      # 步驟 2：Clippy lint 檢查
      - name: Clippy lints
        run: cargo clippy --all-targets --all-features

      # 步驟 3：編譯
      - name: Build
        run: cargo build --all-features

      # 步驟 4：執行測試
      - name: Test
        run: cargo test --all-features --workspace
"#;

/// 對應的最小 Cargo.toml 設定
const CARGO_TOML_BASIC: &str = r#"
[package]
name = "myapp"
version = "0.1.0"
edition = "2021"
# 設定最低支援的 Rust 版本
rust-version = "1.75.0"

[dependencies]
# 視專案需求加入依賴

[dev-dependencies]
# 測試相關依賴
"#;

/// 最簡單的 .gitignore（Rust 專案）
const GITIGNORE_TEMPLATE: &str = r#"
# Rust 編譯產物
/target/

# 編輯器設定
.vscode/
.idea/
*.swp
*.swo

# 環境變數（不要提交機密）
.env
.env.local

# OS 檔案
.DS_Store
Thumbs.db
"#;

/// 在 Cargo.toml 中設定 MSRV 的說明
const MSRV_EXPLANATION: &str = r#"
# MSRV（Minimum Supported Rust Version）設定說明
#
# 在 Cargo.toml 中加入 rust-version 欄位：
#   [package]
#   rust-version = "1.75.0"
#
# 效果：
#   - `cargo build` 會在 Rust 版本過低時提供清楚的錯誤訊息
#   - CI 矩陣應包含 MSRV 版本以確保相容性
#
# 選擇 MSRV 的建議：
#   - 函式庫（library）：盡量支援較低版本（半年到一年前的 stable）
#   - 應用程式（binary）：可以用最新 stable
#   - 參考 Debian/Ubuntu 系統套件的 Rust 版本作為下限
"#;

fn main() {
    println!("=== 最小 GitHub Actions Workflow ===");
    println!("{GITHUB_ACTIONS_BASIC}");

    println!("\n=== 基本 Cargo.toml ===");
    println!("{CARGO_TOML_BASIC}");

    println!("\n=== .gitignore 模板 ===");
    println!("{GITIGNORE_TEMPLATE}");

    println!("\n=== MSRV 說明 ===");
    println!("{MSRV_EXPLANATION}");
}
