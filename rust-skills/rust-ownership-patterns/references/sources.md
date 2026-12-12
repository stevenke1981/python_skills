# rust-ownership-patterns 參考來源

## 官方文件

1. **The Rust Programming Language - Ch.4: Understanding Ownership**
   - URL: https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html
   - 摘要：官方教學書的所有權章節，涵蓋 ownership rules、references & borrowing、slice type。最權威的入門資源。

2. **The Rust Programming Language - Ch.10.3: Validating References with Lifetimes**
   - URL: https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html
   - 摘要：官方教學書的 lifetime 章節，涵蓋 lifetime annotation syntax、lifetime elision rules、struct 中的 lifetime、static lifetime。

3. **The Rust Reference - Interior Mutability**
   - URL: https://doc.rust-lang.org/reference/interior-mutability.html
   - 摘要：`UnsafeCell<T>` 作為所有 interior mutability 的基礎，說明 `Cell<T>`、`RefCell<T>` 的語意保證與限制。

4. **Rust by Example - Scoping Rules**
   - URL: https://doc.rust-lang.org/rust-by-example/scope.html
   - 摘要：以實例驅動的方式展示 RAII、ownership、borrowing、lifetime 的 scope 規則，適合快速查閱。

## 社群資源

5. **Common Rust Lifetime Misconceptions (pretzelhammer)**
   - URL: https://github.com/pretzelhammer/rust-blog/blob/master/posts/common-rust-lifetime-misconceptions.md
   - 摘要：深入剖析 12 個常見的 lifetime 誤解，如 `T: 'static` 不代表值活到程式結束、`&'a T` 與 `T: 'a` 的差異等。進階必讀。

6. **Rust Design Patterns Book - Interior Mutability**
   - URL: https://rust-unofficial.github.io/patterns/patterns/behavioural/interior-mutability.html
   - 摘要：以設計模式角度說明 `Cell`/`RefCell` 的使用時機與替代方案，包含反模式警告。

7. **Rust Compiler Error Index**
   - URL: https://doc.rust-lang.org/error_codes/
   - 摘要：所有編譯器錯誤碼的官方說明。E0382、E0502、E0597、E0106 等所有權相關錯誤的詳細解釋與修復範例。

8. **Rust API Guidelines - Ownership Conventions**
   - URL: https://rust-lang.github.io/api-guidelines/
   - 摘要：官方 API 設計指南中關於函式參數是否該取 ownership 或 borrow 的慣例，如何設計符合人體工學的 API。
