# Rust Prompt Templates — 參考來源

## 官方文件

1. **The Rust Programming Language Book**
   - URL: https://doc.rust-lang.org/book/
   - 摘要：Rust 官方教學書，涵蓋 ownership、borrowing、lifetime、trait、error handling 等核心概念。所有 prompt 模板中的 Rust 技術約束均以此為基準。

2. **Rust Reference**
   - URL: https://doc.rust-lang.org/reference/
   - 摘要：Rust 語言的正式規範文件，包含語法定義、型別系統規則、unsafe 語意。Debug 類 prompt 對照錯誤分析需參考此文件。

3. **Rust API Guidelines**
   - URL: https://rust-lang.github.io/api-guidelines/
   - 摘要：Rust 官方的 API 設計慣例（命名、型別設計、文件格式）。程式碼生成與文件生成類 prompt 的品質標準。

4. **Rust Compiler Error Index**
   - URL: https://doc.rust-lang.org/error_codes/
   - 摘要：所有 `E0xxx` 編譯錯誤的官方解釋。Debug 類 prompt 模板（Template 2.1）的核心參考。

5. **Rust Edition Guide**
   - URL: https://doc.rust-lang.org/edition-guide/
   - 摘要：各 Rust edition（2015/2018/2021/2024）的變更說明，確保 prompt 中指定正確的 edition。

## 社群資源

6. **Rust Design Patterns (Unofficial Book)**
   - URL: https://rust-unofficial.github.io/patterns/
   - 摘要：收錄 Rust 慣用設計模式（Builder、Newtype、Typestate 等）與反模式。程式碼生成 prompt 的模式字典。

7. **Rust by Example**
   - URL: https://doc.rust-lang.org/rust-by-example/
   - 摘要：透過範例學習 Rust，每個概念附帶可編譯的程式碼。作為 prompt 產出的範例風格參考。

8. **Blessed.rs — Unofficial Crate Guide**
   - URL: https://blessed.rs/crates
   - 摘要：按功能領域推薦 Rust crate（HTTP / 序列化 / CLI / 日誌 / 加密）。程式碼生成 prompt 中的依賴推薦來源。

9. **Rust Cookbook**
   - URL: https://rust-lang-nursery.github.io/rust-cookbook/
   - 摘要：常見任務的 Rust 食譜（檔案 I/O、HTTP、JSON、並行等），prompt 產出的實務程式碼範例參考。

## AI Prompt 工程

10. **Anthropic Prompt Engineering Guide**
    - URL: https://docs.anthropic.com/en/docs/build-with-claude/prompt-engineering/overview
    - 摘要：Claude 官方的 prompt 設計指南，涵蓋角色設定、chain of thought、few-shot 範例。本模板庫的 prompt 結構設計基礎。

11. **OpenAI Best Practices for Prompt Engineering**
    - URL: https://platform.openai.com/docs/guides/prompt-engineering
    - 摘要：GPT 系列模型的 prompt 最佳實踐（明確指令、分隔符、步驟分解、參考文本）。跨模型適用的 prompt 技巧。

12. **GitHub Copilot Documentation**
    - URL: https://docs.github.com/en/copilot
    - 摘要：GitHub Copilot 的使用指南與提示技巧，包含如何在編輯器中撰寫有效的 inline prompt。

## 效能與測試

13. **The Rust Performance Book**
    - URL: https://nnethercote.github.io/perf-book/
    - 摘要：Rust 效能優化的實務指南，涵蓋 profiling 工具、常見瓶頸模式、記憶體配置優化。效能類 prompt 的技術基礎。

14. **proptest Book**
    - URL: https://proptest-rs.github.io/proptest/intro.html
    - 摘要：proptest crate 的官方文件，Property-based testing 的 Rust 實作。測試類 prompt 模板（Template 7.2）的 API 參考。

15. **Rust Testing Reference**
    - URL: https://doc.rust-lang.org/book/ch11-00-testing.html
    - 摘要：Rust 官方測試節（#[test]、#[cfg(test)]、integration tests），測試類 prompt 的結構基準。
