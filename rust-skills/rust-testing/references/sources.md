# rust-testing 參考來源

## 官方文件

1. **The Rust Programming Language — Ch.11 Testing**
   - URL: https://doc.rust-lang.org/book/ch11-00-testing.html
   - 摘要：Rust 官方教材的測試章節，涵蓋 `#[test]`、`assert!` 系列巨集、`#[should_panic]`、`Result<T, E>` 回傳模式、`#[ignore]`、測試組織（單元 vs 整合）、`cargo test` 參數。任何 Rust 測試的起點。

2. **Rust by Example — Testing**
   - URL: https://doc.rust-lang.org/rust-by-example/testing.html
   - 摘要：以範例驅動的測試教學，包含單元測試、文件測試、整合測試的實際程式碼。適合快速查閱語法。

3. **Rust Reference — Testing attributes**
   - URL: https://doc.rust-lang.org/reference/attributes/testing.html
   - 摘要：`#[test]`、`#[bench]`、`#[should_panic]`、`#[ignore]` 的正式語言規格。

## 屬性測試

4. **proptest Book**
   - URL: https://proptest-rs.github.io/proptest/intro.html
   - 摘要：proptest 的完整教學，涵蓋策略組合子（Strategy combinators）、shrinking 機制、`prop_compose!` 自訂策略、與 quickcheck 的比較。

5. **proptest crate (crates.io)**
   - URL: https://crates.io/crates/proptest
   - 摘要：最新版本與 changelog，目前穩定版 1.6.x。

## Mocking

6. **mockall crate docs**
   - URL: https://docs.rs/mockall/latest/mockall/
   - 摘要：`#[automock]` 使用方法、`expect_*`、`returning`、`times`、`withf` 等 API。支援泛型 trait、async trait、&self / &mut self 方法。

7. **mockall GitHub**
   - URL: https://github.com/asomers/mockall
   - 摘要：原始碼與 issue tracker，常見問題（lifetime、generic bounds）的解決方案都在 issue 中。

## 覆蓋率

8. **cargo-llvm-cov GitHub**
   - URL: https://github.com/taiki-e/cargo-llvm-cov
   - 摘要：基於 LLVM source-based coverage 的覆蓋率工具。支援 `--html`、`--lcov`、`--fail-under-lines` 等參數。與 cargo-nextest 整合良好。

9. **Rust Coverage Instrumentation (rustc book)**
   - URL: https://doc.rust-lang.org/rustc/instrument-coverage.html
   - 摘要：底層 `-C instrument-coverage` flag 的說明，了解 llvm-cov 的運作原理。

## 測試執行器

10. **cargo-nextest 官網**
    - URL: https://nexte.st/
    - 摘要：下一代 Rust 測試執行器，每個測試在獨立程序中執行，支援平行加速、重試策略、JUnit 報告產出、filter expressions。

## 參數化測試

11. **rstest crate docs**
    - URL: https://docs.rs/rstest/latest/rstest/
    - 摘要：`#[rstest]` 參數化測試與 `#[fixture]` 測試 fixture 模式。支援 async fixture、矩陣組合。

## 社群資源

12. **Rust Testing Best Practices (2024)**
    - URL: https://blog.rust-lang.org/inside-rust/
    - 摘要：Rust 官方部落格中關於測試策略的最新建議，包含 test organization patterns。

13. **Blessed.rs — Testing**
    - URL: https://blessed.rs/crates#section-testing-heading
    - 摘要：社群推薦的測試相關 crate 清單，含使用者評價與分類。
