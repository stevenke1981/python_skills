# rust-unsafe-guide 參考來源

## 官方文件

1. **The Rustonomicon — The Dark Arts of Unsafe Rust**
   - https://doc.rust-lang.org/nomicon/
   - unsafe Rust 的權威指南，涵蓋記憶體模型、生命週期、未初始化記憶體、transmute、
     Subtyping/Variance、PhantomData、unbounded lifetime 等進階主題。
     所有學習 unsafe Rust 的起點。

2. **Rust Reference — Unsafety**
   - https://doc.rust-lang.org/reference/unsafety.html
   - 官方語言規範中對 unsafe 關鍵字的定義，列出五種 unsafe 操作、
     `unsafe fn`、`unsafe trait`、`unsafe impl` 的精確語義。

3. **Rust Reference — Behavior considered undefined**
   - https://doc.rust-lang.org/reference/behavior-considered-undefined.html
   - 官方列出的 UB 完整清單：dangling/null pointer deref、data race、
     invalid discriminant、breaking aliasing rules、uninitialized memory 等。

4. **std::pin Module Documentation**
   - https://doc.rust-lang.org/std/pin/index.html
   - Pin API 官方文件，解釋 structural pinning、`Pin<P>` 的 invariant、
     為何自引用結構需要 Pin 以及如何正確實作。

5. **std::mem::transmute Documentation**
   - https://doc.rust-lang.org/std/mem/fn.transmute.html
   - transmute 函式的官方文件，包含大量安全/危險用法範例、
     替代方案建議（`as`、`from_bits`、pointer cast）。

## 工具

6. **Miri — An interpreter for Rust's mid-level intermediate representation**
   - https://github.com/rust-lang/miri
   - Rust 官方的 UB 偵測直譯器。可偵測 out-of-bounds、use-after-free、
     data race、Stacked Borrows 違規、未初始化讀取等問題。
     安裝：`rustup +nightly component add miri`。

7. **cargo-careful — Extra UB checks beyond Miri**
   - https://github.com/RalfJung/cargo-careful
   - 以啟用額外 debug assertion 的方式執行標準庫，偵測 Miri 無法覆蓋的邊界情況。
     由 Miri 主要維護者 Ralf Jung 開發。

## 社群資源

8. **Unsafe Code Guidelines Reference (UCG)**
   - https://rust-lang.github.io/unsafe-code-guidelines/
   - Rust 語言團隊的 unsafe 規範提案，定義 Rust 的記憶體模型、
     layout 保證、validity invariant 等尚在討論中的規範。

9. **Ralf Jung's Blog — "Stacked Borrows" series**
   - https://www.ralfj.de/blog/
   - Miri 與 Stacked Borrows 模型的主要設計者，系列文章深入解釋
     Rust 的別名模型（Stacked Borrows → Tree Borrows 演進）。

10. **Learn Rust With Entirely Too Many Linked Lists**
    - https://rust-unofficial.github.io/too-many-lists/
    - 透過實作各種鏈結串列學習 unsafe Rust 的經典教材。
      涵蓋 raw pointer、`NonNull`、`ManuallyDrop` 和 Miri 驗證。

11. **Rust Design Patterns — FFI Patterns**
    - https://rust-unofficial.github.io/patterns/patterns/ffi/
    - FFI unsafe 模式的最佳實踐，包含 safe wrapper 設計策略。

12. **Jon Gjengset — "Crust of Rust: Unsafe" (YouTube)**
    - https://www.youtube.com/watch?v=THaFsJYDEOY
    - 實務導向的 unsafe Rust 教學影片，涵蓋記憶體配置、
      raw pointer 操作、safe abstraction 設計。
