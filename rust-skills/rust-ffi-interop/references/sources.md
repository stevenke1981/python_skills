# rust-ffi-interop 參考來源

## 官方文件

1. **The Rustonomicon — FFI**
   - URL: https://doc.rust-lang.org/nomicon/ffi.html
   - 摘要: Rust 官方 unsafe 指南中的 FFI 章節，涵蓋 `extern`、`#[repr(C)]`、回呼函式、可變引數等底層互操作細節。

2. **Rust Reference — Type Layout**
   - URL: https://doc.rust-lang.org/reference/type-layout.html
   - 摘要: `repr(Rust)`、`repr(C)`、`repr(transparent)`、`repr(packed)` 等佈局保證的正式規格。

3. **std::ffi Module Documentation**
   - URL: https://doc.rust-lang.org/std/ffi/index.html
   - 摘要: `CString`、`CStr`、`OsString`、`OsStr` 等 FFI 字串型別的 API 文件與安全使用指引。

## PyO3 生態系

4. **PyO3 User Guide (v0.23)**
   - URL: https://pyo3.rs/v0.23/
   - 摘要: PyO3 0.23 完整指南，包含 `Bound<'py, T>` API、`#[pyclass]`、`#[pyfunction]`、錯誤處理、GIL 管理。

5. **PyO3 GitHub Repository**
   - URL: https://github.com/PyO3/pyo3
   - 摘要: 原始碼、範例、CHANGELOG、issue tracker。關注 0.23 breaking changes 與遷移指南。

6. **maturin Documentation**
   - URL: https://www.maturin.rs/
   - 摘要: PyO3 專案的建置與發布工具，支援 wheel 產生、cross-compilation、混合 Python/Rust 專案結構。

## C 互操作工具

7. **cbindgen User Guide**
   - URL: https://github.com/mozilla/cbindgen/blob/master/docs.md
   - 摘要: Mozilla 開發的工具，從 Rust crate 自動產生 C/C++ header。支援 `cbindgen.toml` 設定檔客製化輸出。

8. **rust-bindgen User Guide**
   - URL: https://rust-lang.github.io/rust-bindgen/
   - 摘要: 官方維護，從 C/C++ header 自動產生 Rust FFI 繫結。涵蓋 `build.rs` 整合、allowlist/blocklist、型別映射。

9. **bindgen GitHub Repository**
   - URL: https://github.com/rust-lang/rust-bindgen
   - 摘要: 原始碼與範例，包含 `CargoCallbacks`、自訂 `ParseCallbacks`、偵錯繫結產生問題的方法。

## 社群資源與深度文章

10. **The Rust FFI Omnibus**
    - URL: https://jakegoulding.com/rust-ffi-omnibus/
    - 摘要: Jake Goulding 維護的實戰指南，涵蓋整數、字串、slice、物件等多種型別的 FFI 傳遞範式。

11. **Rust and C Interoperability — LogRocket Blog**
    - URL: https://blog.logrocket.com/rust-and-c-interoperability/
    - 摘要: 圖文並茂的 Rust ↔ C 雙向互操作教學，包含 struct 傳遞、回呼函式、動態載入。

12. **Rustonomicon — Unwinding**
    - URL: https://doc.rust-lang.org/nomicon/unwinding.html
    - 摘要: panic 在 FFI 邊界的行為分析，`catch_unwind` 的限制與正確使用方式。

## WASM 相關

13. **wasm-bindgen Guide**
    - URL: https://rustwasm.github.io/docs/wasm-bindgen/
    - 摘要: Rust → WASM 的高階繫結工具，支援 JS 型別映射、closures、async 等。

14. **wasm-pack Documentation**
    - URL: https://rustwasm.github.io/wasm-pack/
    - 摘要: WASM 打包工具，整合 wasm-bindgen、wasm-opt，產出 npm 可發布的套件。
