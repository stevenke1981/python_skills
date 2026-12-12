# rust-error-handling 參考來源

## 官方文件
1. **The Rust Programming Language Ch.9 – Error Handling**
   - URL: https://doc.rust-lang.org/book/ch09-00-error-handling.html
   - 摘要：Rust 官方教學，涵蓋 `panic!`、`Result<T,E>`、`?` 運算子、何時該 panic 的完整指引。

2. **Rust by Example – Error Handling**
   - URL: https://doc.rust-lang.org/rust-by-example/error.html
   - 摘要：以範例驅動的方式展示 Option/Result、多錯誤類型處理、Boxing errors、自訂 Error 等。

3. **Rust Reference – std::error::Error trait**
   - URL: https://doc.rust-lang.org/std/error/trait.Error.html
   - 摘要：Error trait 的 API 文件，包含 `source()`、`provide()`（nightly）及 Display 需求說明。

4. **Rust API Guidelines – Error handling (C-GOOD-ERR)**
   - URL: https://rust-lang.github.io/api-guidelines/interoperability.html#c-good-err
   - 摘要：Rust 官方 API 設計指南中對 Error 類型的命名、Send/Sync 邊界與文件要求。

## Crate 文件
5. **thiserror 2.0**
   - URL: https://docs.rs/thiserror/2/thiserror/
   - 摘要：derive(Error) 巨集、`#[error()]` 格式、`#[from]` 自動轉換、`#[source]` 標記、透明傳遞（transparent）。

6. **anyhow 1.x**
   - URL: https://docs.rs/anyhow/latest/anyhow/
   - 摘要：`anyhow::Result`、`Context` trait、`bail!`/`ensure!` 巨集、error chain 遍歷、backtrace 支持。

7. **color-eyre 0.6**
   - URL: https://docs.rs/color-eyre/latest/color_eyre/
   - 摘要：anyhow 替代方案，提供彩色格式化錯誤輸出、SpanTrace 整合，適合 CLI 工具的使用者體驗。

## 社群文章
8. **Designing error types in Rust – mmapped.blog**
   - URL: https://mmapped.blog/posts/12-rust-error-handling.html
   - 摘要：深度分析 Library 與 Application 錯誤設計策略、何時用 enum vs struct、何時用 anyhow。

9. **Comprehensive Rust – Error Handling Module (Google)**
   - URL: https://google.github.io/comprehensive-rust/error-handling.html
   - 摘要：Google 內部 Rust 教學的錯誤處理章節，簡潔且務實地展示 thiserror/anyhow 搭配用法。

10. **Error Handling in Rust – Andrew Gallant (BurntSushi)**
    - URL: https://blog.burntsushi.net/rust-error-handling/
    - 摘要：Rust 錯誤處理的經典長文，從基礎到進階，討論各種 Error crate 的演進歷史與選擇理由。
