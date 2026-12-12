# rust-performance 參考來源

## 官方與權威文件

1. **The Rust Performance Book**
   - URL: https://nnethercote.github.io/perf-book/
   - 摘要：由 Nicholas Nethercote（Firefox/rustc 效能工程師）維護的效能優化指南，涵蓋 profiling 工具、編譯設定、型別佈局、配置策略、迭代器等全方位主題。是 Rust 效能優化的首要參考資料。

2. **Criterion.rs User Guide**
   - URL: https://bheisler.github.io/criterion.rs/book/
   - 摘要：Criterion 微基準測試框架的官方文件。詳述 benchmark group、comparison、custom measurements、統計分析方法、HTML 報告生成、以及與 `cargo bench` 整合的最佳實踐。

3. **The Rust Reference — Conditional Compilation & Profile**
   - URL: https://doc.rust-lang.org/cargo/reference/profiles.html
   - 摘要：Cargo profile（dev / release / bench / test）的官方規格說明，包含 `opt-level`、`lto`、`codegen-units`、`debug`、`strip`、`panic` 等所有可調參數。

## 工具文件

4. **flamegraph-rs**
   - URL: https://github.com/flamegraph-rs/flamegraph
   - 摘要：Cargo 子命令 `cargo flamegraph`，整合 `perf`（Linux）與 `dtrace`（macOS）生成 SVG 火焰圖。支援 `--flamechart` 時序模式與自訂 `perf` 參數。

5. **DHAT-rs**
   - URL: https://github.com/nnethercote/dhat-rs
   - 摘要：純 Rust 實現的堆記憶體分析器，無需 Valgrind。可追蹤每次配置的呼叫堆疊、存活時間、配置次數。生成 JSON 報告，搭配 DHAT Viewer（Firefox 內建）使用。

6. **cargo-show-asm**
   - URL: https://github.com/pacak/cargo-show-asm
   - 摘要：命令列工具，直接輸出指定函式的組合語言、LLVM IR 或 MIR。用於確認內聯、向量化是否如預期觸發。

7. **Bumpalo — Arena Allocator**
   - URL: https://docs.rs/bumpalo/latest/bumpalo/
   - 摘要：快速 bump allocation 庫，提供 `Bump` arena 與 `bumpalo::collections`（`Vec`、`String`）。適合大量短生命週期物件的批量配置與一次釋放場景。

## 社群與深度文章

8. **Cheap tricks for high-performance Rust**
   - URL: https://deterministic.space/high-performance-rust.html
   - 摘要：Pascal Hertleif 撰寫的實用效能技巧彙整，涵蓋 `lto`、`codegen-units`、`target-cpu`、`RUSTFLAGS` 等編譯選項的效果與取捨。

9. **How to write fast Rust code（fasterthanlime）**
   - URL: https://fasterthanli.me/articles/a-half-hour-to-learn-rust
   - 摘要：以實際案例講解 Rust 效能特性，包含零成本抽象的組合語言證明、iterator fusion、以及 cache-friendly 資料佈局。

10. **AHash — A faster hash for HashMap**
    - URL: https://github.com/tkaitchuck/aHash
    - 摘要：利用 AES-NI 硬體指令實現的高效能 hasher，兼顧速度與 DoS 安全性。Benchmark 顯示比預設 SipHash 快 2-5 倍，是 HashBrown（Rust HashMap 底層）的推薦替代。

11. **rustc-hash（FxHash）**
    - URL: https://crates.io/crates/rustc-hash
    - 摘要：rustc 內部使用的 FxHash 實現，適用於整數 key 或已知安全場景。速度極快但不具備 DoS 保護。v2.x 版本支援 `FxBuildHasher`。

12. **Rust Compiler Performance Working Group**
    - URL: https://github.com/rust-lang/rustc-perf
    - 摘要：rustc 效能追蹤基礎設施。包含 benchmark suite、歷史數據、以及測量方法論，展示 Rust 社群對效能的重視與最佳實踐。

## 影片與演講

13. **RustConf — "Benchmarking and Profiling Rust" talks**
    - URL: https://www.youtube.com/results?search_query=rustconf+benchmark+profiling
    - 摘要：多場 RustConf 演講涵蓋 criterion 實戰、profiling 工作流程、以及效能退化偵測的 CI 整合策略。
