# Rust Skills 索引

> AI Agent 用 Rust 語言技能檔案索引。每個 skill 為獨立資料夾，包含 SKILL.md 主文件、參考來源、及三級程式碼範例。

| # | Skill 名稱 | 一句話描述 | 路徑 |
|---|-----------|-----------|------|
| 1 | `rust-project-init` | Cargo 專案初始化、workspace 設定、目錄結構與 Cargo.toml 最佳實踐 | [`rust-project-init/SKILL.md`](rust-project-init/SKILL.md) |
| 2 | `rust-ownership-patterns` | Ownership / Borrowing / Lifetime 模式、anti-patterns 與編譯器錯誤修復 | [`rust-ownership-patterns/SKILL.md`](rust-ownership-patterns/SKILL.md) |
| 3 | `rust-error-handling` | Result/Option、thiserror/anyhow、自訂 Error 類型與 ? 運算子 | [`rust-error-handling/SKILL.md`](rust-error-handling/SKILL.md) |
| 4 | `rust-async-runtime` | tokio runtime、async/await、channel 通訊與 task spawn 策略 | [`rust-async-runtime/SKILL.md`](rust-async-runtime/SKILL.md) |
| 5 | `rust-testing` | #[test] 單元測試、proptest 屬性測試、mockall、coverage 工具 | [`rust-testing/SKILL.md`](rust-testing/SKILL.md) |
| 6 | `rust-design-patterns` | Builder/Newtype/Typestate/RAII/Interior Mutability 等慣用模式 | [`rust-design-patterns/SKILL.md`](rust-design-patterns/SKILL.md) |
| 7 | `rust-ffi-interop` | PyO3/cbindgen/bindgen、Rust ↔ C/Python 互操作與記憶體安全 | [`rust-ffi-interop/SKILL.md`](rust-ffi-interop/SKILL.md) |
| 8 | `rust-unsafe-guide` | unsafe 區塊使用準則、安全封裝策略與 Miri 驗證 | [`rust-unsafe-guide/SKILL.md`](rust-unsafe-guide/SKILL.md) |
| 9 | `rust-performance` | 零成本抽象、criterion benchmark、flamegraph profiling 與記憶體優化 | [`rust-performance/SKILL.md`](rust-performance/SKILL.md) |
| 10 | `rust-crate-selection` | 按領域推薦 crate、選擇標準與版本鎖定策略 | [`rust-crate-selection/SKILL.md`](rust-crate-selection/SKILL.md) |
| 11 | `rust-ci-deploy` | GitHub Actions/GitLab CI、cross-compilation、cargo-dist 發布 | [`rust-ci-deploy/SKILL.md`](rust-ci-deploy/SKILL.md) |
| 12 | `rust-prompt-templates` | AI 輔助 Rust 開發的 7 大類 21 個提示詞模板 | [`rust-prompt-templates/SKILL.md`](rust-prompt-templates/SKILL.md) |

## 目錄結構

```
rust-skills/
├── index.md                          ← 本索引
├── SUMMARY.md                        ← 研究摘要
├── rust-project-init/
│   ├── SKILL.md
│   ├── references/sources.md
│   └── examples/{basic,intermediate,advanced}.rs
├── rust-ownership-patterns/
│   ├── SKILL.md
│   ├── references/sources.md
│   └── examples/{basic,intermediate,advanced}.rs
├── rust-error-handling/
│   ├── SKILL.md
│   ├── references/sources.md
│   └── examples/{basic,intermediate,advanced}.rs
├── rust-async-runtime/
│   ├── SKILL.md
│   ├── references/sources.md
│   └── examples/{basic,intermediate,advanced}.rs
├── rust-testing/
│   ├── SKILL.md
│   ├── references/sources.md
│   └── examples/{basic,intermediate,advanced}.rs
├── rust-design-patterns/
│   ├── SKILL.md
│   ├── references/sources.md
│   └── examples/{basic,intermediate,advanced}.rs
├── rust-ffi-interop/
│   ├── SKILL.md
│   ├── references/sources.md
│   └── examples/{basic,intermediate,advanced}.rs
├── rust-unsafe-guide/
│   ├── SKILL.md
│   ├── references/sources.md
│   └── examples/{basic,intermediate,advanced}.rs
├── rust-performance/
│   ├── SKILL.md
│   ├── references/sources.md
│   └── examples/{basic,intermediate,advanced}.rs
├── rust-crate-selection/
│   ├── SKILL.md
│   ├── references/sources.md
│   └── examples/{basic,intermediate,advanced}.rs
├── rust-ci-deploy/
│   ├── SKILL.md
│   ├── references/sources.md
│   └── examples/{basic,intermediate,advanced}.rs
└── rust-prompt-templates/
    ├── SKILL.md
    ├── references/sources.md
    └── examples/{basic,intermediate,advanced}.rs
```

## 使用方式

1. AI Agent 根據使用者問題，比對 SKILL.md frontmatter 的 `description` 觸發詞
2. 載入對應 skill 的 SKILL.md 作為上下文
3. 必要時參考 `references/` 和 `examples/` 取得更深入的範例與來源
