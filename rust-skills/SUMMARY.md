# Rust Skills 研究摘要

> 本文件為 12 個 Rust 語言技能檔案的整體研究摘要報告。

## 統計總覽

| 指標 | 數值 |
|------|------|
| Skill 總數 | 12 |
| SKILL.md 總行數（估計） | ~3,800 |
| 參考來源總數 | ~130+ |
| 程式碼範例總數 | 36（每 skill 3 個，分 Basic/Intermediate/Advanced） |
| 涵蓋 Rust Edition | 2024（Rust 1.85+）|

## 各 Skill 品質自評

| # | Skill | 行數 | 錯誤表 | 來源數 | 自評 | 備註 |
|---|-------|------|--------|--------|------|------|
| 1 | rust-project-init | ~293 | 5 | 8 | **A** | Cargo workspace、features、profiles 全面覆蓋 |
| 2 | rust-ownership-patterns | ~289 | 8 | 8 | **A** | E0382~E0597 編譯器錯誤完整對照 |
| 3 | rust-error-handling | ~297 | 7 | 6 | **A** | thiserror 2.0 + anyhow 雙軌策略清晰 |
| 4 | rust-async-runtime | ~362 | 7 | 8 | **A** | tokio 1.44 全功能覆蓋，含 graceful shutdown |
| 5 | rust-testing | ~362 | 8 | 13 | **A** | mockall + proptest + cargo-nextest + coverage |
| 6 | rust-design-patterns | ~313 | 5+ | 12 | **A** | 12 種模式索引，typestate builder 範例精確 |
| 7 | rust-ffi-interop | ~421 | 8 | 14 | **A** | PyO3 0.23 + cbindgen + bindgen 三工具鏈 |
| 8 | rust-unsafe-guide | ~281 | 10 | 12 | **A** | Miri 流程、5 種超能力、UB 清單完備 |
| 9 | rust-performance | ~303 | 10 | 13 | **A** | criterion 0.5 + flamegraph + arena allocator |
| 10 | rust-crate-selection | ~297 | 7 | 16 | **A** | 12 領域推薦、2025 最新版本已驗證 |
| 11 | rust-ci-deploy | ~405 | 7 | 14 | **A** | GitHub Actions + Docker + cargo-dist 完整流程 |
| 12 | rust-prompt-templates | ~500 | 7 | 15 | **A** | 7 大類 21 個 prompt 模板，獨特 AI 輔助技能 |

## Phase 完成報告

### Phase 1 — 核心基礎
- **已完成**：rust-project-init、rust-ownership-patterns、rust-error-handling
- 涵蓋 Rust 最核心的專案建立、所有權系統、錯誤處理三大支柱

### Phase 2 — 實戰能力
- **已完成**：rust-async-runtime、rust-testing、rust-design-patterns
- 涵蓋非同步程式設計、測試驅動開發、慣用設計模式

### Phase 3 — 進階與工具鏈
- **已完成**：rust-ffi-interop、rust-unsafe-guide、rust-performance
- 涵蓋跨語言互操作、unsafe 安全使用、效能調校

### Phase 4 — 生態系與 AI 輔助
- **已完成**：rust-crate-selection、rust-ci-deploy、rust-prompt-templates
- 涵蓋生態系導航、CI/CD 部署、AI 輔助開發

## 研究發現

### 生態系趨勢（2025）
1. **thiserror 2.0** 已穩定，`#[error(transparent)]` 更靈活
2. **tokio 1.44** 新增 `JoinSet` 改善並行任務管理
3. **axum 0.8** 成為首選 web 框架，與 tower 生態深度整合
4. **cargo-dist** 簡化 binary 發布流程，支援 GitHub/GitLab
5. **Rust Edition 2024** 引入 `gen` blocks（實驗性）、改善 lifetime capture rules

### 常見陷阱 Top 5
1. 在 async context 中使用 `std::sync::Mutex`（應用 `tokio::sync::Mutex`）
2. 過度 `.clone()` 代替正確的借用設計
3. 在 FFI boundary 讓 panic 跨越語言邊界（導致 UB）
4. Debug 模式下測量效能（opt-level=0 結果不可靠）
5. 忽略 `Cargo.lock` 的版本控制（binary crate 應該 commit）

## 未來補充建議

| 項目 | 優先度 | 說明 |
|------|--------|------|
| rust-wasm-guide | 中 | WebAssembly 目標編譯與 wasm-bindgen |
| rust-embedded | 低 | no_std 嵌入式開發 |
| rust-networking | 中 | 網路程式設計（TCP/UDP/HTTP server 底層） |
| rust-macro-guide | 高 | 過程式巨集與宣告式巨集 |
| rust-database | 中 | sqlx/diesel/sea-orm 深度模式 |
