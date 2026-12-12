# rust-project-init 參考來源

## 官方文件

### 1. The Cargo Book — Manifest Format
- **URL**: https://doc.rust-lang.org/cargo/reference/manifest.html
- **摘要**: Cargo.toml 完整欄位參考，涵蓋 `[package]`、`[dependencies]`、`[features]`、`[profile.*]`、`[lints]` 等所有 section 的語法與語意說明。是撰寫 Cargo.toml 時最權威的規格文件。

### 2. The Cargo Book — Workspaces
- **URL**: https://doc.rust-lang.org/cargo/reference/workspaces.html
- **摘要**: Workspace 設定指南，說明 `[workspace]`、`members`、`exclude`、`resolver`、`[workspace.dependencies]`、`[workspace.package]` 繼承機制，以及 virtual manifest 與 root package 的差異。

### 3. The Rust Programming Language — Ch.7 Packages, Crates, and Modules
- **URL**: https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html
- **摘要**: Rust 官方教學書的專案結構章節，涵蓋 package 與 crate 的關系、模組樹設計、`pub` 可見性控制、`use` 路徑引入、模組拆分到多個檔案的方法。

### 4. Rust Edition Guide
- **URL**: https://doc.rust-lang.org/edition-guide/
- **摘要**: Rust edition 演進說明（2015 → 2018 → 2021 → 2024），每個 edition 的新特性、遷移步驟、以及 `cargo fix --edition` 自動遷移工具使用方式。Edition 2024 需要 Rust 1.85+。

### 5. The Cargo Book — Features
- **URL**: https://doc.rust-lang.org/cargo/reference/features.html
- **摘要**: Cargo features 完整指南，說明 optional dependencies、`dep:` 前綴語法、feature 組合、default features、以及 feature resolver v2 的行為。

## 社群資源

### 6. Blessed.rs — An Unofficial Guide to the Rust Ecosystem
- **URL**: https://blessed.rs/crates
- **摘要**: 社群維護的 Rust crate 推薦清單，依功能領域分類（序列化、HTTP、CLI、日誌、錯誤處理等），幫助新手在 crates.io 的海量 crate 中快速選擇經過驗證的高品質套件。

### 7. The Cargo Book — Profiles
- **URL**: https://doc.rust-lang.org/cargo/reference/profiles.html
- **摘要**: Build profile 設定參考，包括 `opt-level`、`debug`、`lto`、`codegen-units`、`strip`、`panic` 等選項，以及自訂 profile 與 profile 繼承。對 release 最佳化調校至關重要。

### 8. Rust API Guidelines — Project Layout
- **URL**: https://rust-lang.github.io/api-guidelines/
- **摘要**: Rust 官方 API 設計指引，涵蓋命名慣例、型別安全設計、文件註解風格，以及 crate 公開 API 的組織方式。適用於設計 library crate 的公開介面。
