# rust-async-runtime 參考來源

## 官方文件

1. **Tokio Tutorial**
   - URL: https://tokio.rs/tokio/tutorial
   - 摘要: 官方入門教學，涵蓋 spawning、shared state、channels、I/O、framing。從零開始建構 mini-Redis，是學習 tokio 最佳起點。

2. **Asynchronous Programming in Rust (async book)**
   - URL: https://rust-lang.github.io/async-book/
   - 摘要: Rust 官方 async book，解釋 Future trait、Pin、Waker、executor 原理。適合理解底層機制。

3. **Tokio API Documentation (docs.rs)**
   - URL: https://docs.rs/tokio/latest/tokio/
   - 摘要: tokio 1.x 完整 API 參考，包含 runtime、sync、net、fs、io、time 等所有模組文檔。

4. **Rust Edition Guide — 2024 Edition**
   - URL: https://doc.rust-lang.org/edition-guide/rust-2024/
   - 摘要: Rust 2024 edition 變更說明，包括原生 async fn in trait 支援，不再需要 async-trait crate。

## 社群資源

5. **Alice Ryhl — Actors with Tokio**
   - URL: https://ryhl.io/blog/actors-with-tokio/
   - 摘要: 使用 mpsc channel 實作 actor 模式的實戰教學。展示如何結合 oneshot 做 request-response，是 channel 設計模式的最佳範例。

6. **Jon Gjengset — Decrusting the tokio crate (YouTube)**
   - URL: https://www.youtube.com/watch?v=o2ob8zkeq2s
   - 摘要: 深入解析 tokio 內部架構：work-stealing scheduler、I/O driver、timer wheel。適合需要了解 runtime 底層運作的開發者。

7. **Tokio Blog — Announcing Tokio 1.0**
   - URL: https://tokio.rs/blog/2020-12-tokio-1-0
   - 摘要: tokio 1.0 穩定版的設計哲學與架構決策，包括為何選擇 work-stealing、channel 設計比較。

8. **Blessed.rs — Async Runtime**
   - URL: https://blessed.rs/crates#section-async-heading
   - 摘要: Rust 社群推薦的 async 生態系 crate 清單，包含 runtime、channel、stream、utility 等分類。
