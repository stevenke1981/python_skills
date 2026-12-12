# rust-design-patterns 參考來源

## 官方與準官方文件

1. **Rust Design Patterns Book**
   - URL: https://rust-unofficial.github.io/patterns/
   - 摘要：社群維護的 Rust 設計模式集，涵蓋 Builder、Newtype、Typestate、RAII、
     Interior Mutability、Sealed Trait 等核心模式。每個模式附帶動機與範例程式碼。

2. **The Rust Programming Language — Ch.17 OOP Features**
   - URL: https://doc.rust-lang.org/book/ch17-00-oop.html
   - 摘要：說明 trait objects (`dyn Trait`)、動態分派 vs 靜態分派、以及如何在 Rust
     中實現 Strategy / State 等 OOP 設計模式。

3. **Rust API Guidelines — Type Safety**
   - URL: https://rust-lang.github.io/api-guidelines/type-safety.html
   - 摘要：官方 API 設計指南中關於 Newtype、From/Into 轉換、以及型別安全 API 的建議。

4. **Rust Reference — Destructors (Drop)**
   - URL: https://doc.rust-lang.org/reference/destructors.html
   - 摘要：RAII 模式的語言基礎——`Drop` trait 的精確語意、呼叫順序、以及與
     所有權系統的互動方式。

5. **Rust by Example — From/Into**
   - URL: https://doc.rust-lang.org/rust-by-example/conversion/from_into.html
   - 摘要：以互動範例說明 `From` / `Into` trait 的實作與使用慣例。

## 部落格與教學

6. **Cliffle — Rust Typestate Pattern**
   - URL: https://cliffle.com/blog/rust-typestate/
   - 摘要：深入解說 Typestate Pattern 的原理、PhantomData 的作用、以及如何用
     ZST 泛型參數在編譯期約束 API 使用順序。

7. **LogRocket — Design Patterns in Rust**
   - URL: https://blog.logrocket.com/rust-design-patterns/
   - 摘要：實戰導向的模式總覽，包含 Builder、Strategy、Observer 的 Rust 實作，
     並比較 trait object 與 enum dispatch 的性能差異。

8. **Luca Palmieri — Sealed Traits in Rust**
   - URL: https://www.lpalmieri.com/posts/2023-sealed-traits/
   - 摘要：解釋 Sealed Trait 的動機（避免下游破壞性實作）、私有 supertrait 技巧、
     以及在公開 API 設計中的最佳實踐。

## Crate 文件

9. **derive_more 2.0**
   - URL: https://docs.rs/derive_more/2.0.1/derive_more/
   - 摘要：支援 `From`, `Deref`, `Display`, `Into` 等 derive macro，大幅減少
     Newtype 樣板程式碼。

10. **typed-builder 0.20**
    - URL: https://docs.rs/typed-builder/0.20.0/typed_builder/
    - 摘要：以 `#[derive(TypedBuilder)]` 自動生成編譯期型別安全的 Builder，
      支援必填 / 選填 / 預設值語法。

## GitHub 範例專案

11. **rust-unofficial/patterns (GitHub)**
    - URL: https://github.com/rust-unofficial/patterns
    - 摘要：Rust Design Patterns Book 的原始碼倉庫，包含所有模式的可編譯範例。

12. **ferrous-systems/teaching-material**
    - URL: https://github.com/ferrous-systems/teaching-material
    - 摘要：Ferrous Systems 的 Rust 教學材料，含 Typestate、RAII、Interior Mutability
      等主題的講義與練習。
