// advanced.rs — bindgen 綁定 C library + cbindgen 匯出 + catch_unwind panic boundary
//
// 此範例展示三個進階 FFI 模式：
// 1. 使用 bindgen 從 C header 產生 Rust 繫結，並包裝為安全 API
// 2. 使用 cbindgen 匯出 Rust 函式供 C 呼叫
// 3. catch_unwind 攔截 panic，防止未定義行為
//
// 專案結構：
//   my_ffi_lib/
//   ├── Cargo.toml
//   ├── cbindgen.toml
//   ├── build.rs         ← bindgen 產生繫結
//   ├── wrapper.h        ← 指向 C library header
//   └── src/
//       └── lib.rs       ← 本檔案內容

// ===================================================================
// 第一部分：build.rs（bindgen 從 C header 產生 Rust FFI 繫結）
// ===================================================================

// --- 以下為 build.rs 內容，實際專案中應放在 build.rs ---
// ```rust
// // build.rs
// fn main() {
//     // 告訴 cargo 鏈結 zlib
//     println!("cargo:rustc-link-lib=z");
//     // 當 wrapper.h 變動時重新執行 build script
//     println!("cargo:rerun-if-changed=wrapper.h");
//
//     let bindings = bindgen::Builder::default()
//         // 入口 header（通常 #include 目標 library 的 header）
//         .header("wrapper.h")
//         // 只產生我們需要的函式繫結，避免拉入整個 stdlib
//         .allowlist_function("compress2?|uncompress|zlibVersion")
//         .allowlist_type("z_stream")
//         // 自動偵測 cargo 依賴變更
//         .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
//         .generate()
//         .expect("bindgen 無法產生繫結");
//
//     let out_path = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
//     bindings
//         .write_to_file(out_path.join("zlib_bindings.rs"))
//         .expect("無法寫入繫結檔案");
// }
// ```
//
// --- wrapper.h ---
// ```c
// #include <zlib.h>
// ```

// ===================================================================
// 第二部分：安全封裝層（將 unsafe bindgen 繫結包裝為安全 Rust API）
// ===================================================================

/// 底層 FFI 繫結模組（由 bindgen 自動產生）
#[allow(non_upper_case_globals, non_camel_case_types, non_snake_case, dead_code)]
mod ffi {
    // 實際專案中使用：include!(concat!(env!("OUT_DIR"), "/zlib_bindings.rs"));
    // 此處為展示目的手寫等效宣告

    use std::os::raw::{c_char, c_int, c_ulong};

    extern "C" {
        /// zlib 壓縮函式
        pub fn compress(
            dest: *mut u8,
            dest_len: *mut c_ulong,
            source: *const u8,
            source_len: c_ulong,
        ) -> c_int;

        /// zlib 解壓縮函式
        pub fn uncompress(
            dest: *mut u8,
            dest_len: *mut c_ulong,
            source: *const u8,
            source_len: c_ulong,
        ) -> c_int;

        /// 回傳 zlib 版本字串
        pub fn zlibVersion() -> *const c_char;
    }

    /// zlib 錯誤碼
    pub const Z_OK: c_int = 0;
    pub const Z_BUF_ERROR: c_int = -5;
}

/// zlib 安全封裝 — 壓縮錯誤型別
#[derive(Debug)]
pub enum CompressError {
    /// 輸出緩衝區不足
    BufferTooSmall,
    /// zlib 內部錯誤
    ZlibError(i32),
    /// 輸入資料為空
    EmptyInput,
}

impl std::fmt::Display for CompressError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BufferTooSmall => write!(f, "輸出緩衝區不足"),
            Self::ZlibError(code) => write!(f, "zlib 錯誤碼: {}", code),
            Self::EmptyInput => write!(f, "輸入資料為空"),
        }
    }
}

impl std::error::Error for CompressError {}

/// 安全的壓縮函式：將 unsafe FFI 呼叫封裝為 Result
pub fn safe_compress(input: &[u8]) -> Result<Vec<u8>, CompressError> {
    if input.is_empty() {
        return Err(CompressError::EmptyInput);
    }

    // 預估輸出大小：原始大小 + 12 bytes header + 0.1% 額外空間
    let mut dest_len = (input.len() + (input.len() / 1000) + 128) as std::os::raw::c_ulong;
    let mut dest = vec![0u8; dest_len as usize];

    let ret = unsafe {
        ffi::compress(
            dest.as_mut_ptr(),
            &mut dest_len,
            input.as_ptr(),
            input.len() as std::os::raw::c_ulong,
        )
    };

    match ret {
        ffi::Z_OK => {
            dest.truncate(dest_len as usize);
            Ok(dest)
        }
        ffi::Z_BUF_ERROR => Err(CompressError::BufferTooSmall),
        other => Err(CompressError::ZlibError(other)),
    }
}

/// 安全的解壓縮函式
pub fn safe_uncompress(input: &[u8], expected_size: usize) -> Result<Vec<u8>, CompressError> {
    if input.is_empty() {
        return Err(CompressError::EmptyInput);
    }

    let mut dest_len = expected_size as std::os::raw::c_ulong;
    let mut dest = vec![0u8; expected_size];

    let ret = unsafe {
        ffi::uncompress(
            dest.as_mut_ptr(),
            &mut dest_len,
            input.as_ptr(),
            input.len() as std::os::raw::c_ulong,
        )
    };

    match ret {
        ffi::Z_OK => {
            dest.truncate(dest_len as usize);
            Ok(dest)
        }
        ffi::Z_BUF_ERROR => Err(CompressError::BufferTooSmall),
        other => Err(CompressError::ZlibError(other)),
    }
}

/// 取得 zlib 版本字串（安全封裝）
pub fn zlib_version() -> String {
    let ptr = unsafe { ffi::zlibVersion() };
    if ptr.is_null() {
        return String::from("unknown");
    }
    let c_str = unsafe { std::ffi::CStr::from_ptr(ptr) };
    c_str.to_string_lossy().into_owned()
}

// ===================================================================
// 第三部分：cbindgen 匯出層（帶 catch_unwind panic boundary）
// ===================================================================
//
// cbindgen.toml 設定：
// ```toml
// language = "C"
// include_guard = "MY_FFI_LIB_H"
// no_includes = true
// cpp_compat = true
//
// [export]
// prefix = "mylib_"
//
// [fn]
// sort_by = "Name"
// ```

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_uchar};
use std::panic::catch_unwind;
use std::ptr;
use std::slice;

// --- FFI 匯出的錯誤碼常數 ---

/// 操作成功
pub const MYLIB_OK: c_int = 0;
/// 無效引數（null 指標等）
pub const MYLIB_ERR_INVALID_ARG: c_int = -1;
/// 緩衝區不足
pub const MYLIB_ERR_BUFFER_TOO_SMALL: c_int = -2;
/// 壓縮/解壓縮失敗
pub const MYLIB_ERR_COMPRESS_FAILED: c_int = -3;
/// Rust panic 被攔截
pub const MYLIB_ERR_PANIC: c_int = -99;

/// 壓縮資料。成功回傳 MYLIB_OK，失敗回傳負數錯誤碼。
/// `out_len` 會被寫入實際輸出的 byte 數。
///
/// # 安全契約
/// - `input` 必須指向至少 `input_len` bytes 的有效記憶體
/// - `output` 必須指向至少 `output_cap` bytes 的可寫記憶體
/// - `out_len` 不得為 null
#[no_mangle]
pub extern "C" fn mylib_compress(
    input: *const c_uchar,
    input_len: usize,
    output: *mut c_uchar,
    output_cap: usize,
    out_len: *mut usize,
) -> c_int {
    // catch_unwind 攔截所有 panic，絕不讓 panic 跨越 FFI 邊界
    let result = catch_unwind(std::panic::AssertUnwindSafe(|| {
        // 驗證所有外部指標
        if input.is_null() || output.is_null() || out_len.is_null() {
            return MYLIB_ERR_INVALID_ARG;
        }
        if input_len == 0 {
            return MYLIB_ERR_INVALID_ARG;
        }

        // 從原始指標建立安全 slice（不取得所有權）
        let in_slice = unsafe { slice::from_raw_parts(input, input_len) };

        match safe_compress(in_slice) {
            Ok(compressed) => {
                if compressed.len() > output_cap {
                    return MYLIB_ERR_BUFFER_TOO_SMALL;
                }
                unsafe {
                    // 複製到呼叫方的緩衝區
                    ptr::copy_nonoverlapping(
                        compressed.as_ptr(),
                        output,
                        compressed.len(),
                    );
                    *out_len = compressed.len();
                }
                MYLIB_OK
            }
            Err(_) => MYLIB_ERR_COMPRESS_FAILED,
        }
    }));

    // panic 被攔截時回傳特殊錯誤碼
    result.unwrap_or(MYLIB_ERR_PANIC)
}

/// 取得函式庫版本字串。
/// 回傳的指標由函式庫管理，呼叫方**不得**釋放。
#[no_mangle]
pub extern "C" fn mylib_version() -> *const c_char {
    // 靜態字串，生命週期為 'static，無需釋放
    static VERSION: &[u8] = b"0.1.0\0";
    VERSION.as_ptr() as *const c_char
}

/// 配置一個格式化的描述字串。
/// 呼叫方**必須**以 `mylib_free_string` 釋放回傳值。
#[no_mangle]
pub extern "C" fn mylib_describe(code: c_int) -> *mut c_char {
    let result = catch_unwind(|| {
        let desc = match code {
            MYLIB_OK => "成功",
            MYLIB_ERR_INVALID_ARG => "無效引數",
            MYLIB_ERR_BUFFER_TOO_SMALL => "緩衝區不足",
            MYLIB_ERR_COMPRESS_FAILED => "壓縮失敗",
            MYLIB_ERR_PANIC => "內部 panic",
            _ => "未知錯誤",
        };
        match CString::new(desc) {
            Ok(cs) => cs.into_raw(),
            Err(_) => ptr::null_mut(),
        }
    });
    result.unwrap_or(ptr::null_mut())
}

/// 釋放由 `mylib_describe` 配置的字串。
/// 傳入 null 是安全的。
#[no_mangle]
pub extern "C" fn mylib_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe {
            let _ = CString::from_raw(ptr);
        }
    }
}

// ===================================================================
// 第四部分：進階模式 — Opaque Handle（隱藏 Rust 物件細節）
// ===================================================================

/// 不透明控制碼：C 端只持有指標，不知道內部結構
/// 這是跨語言最安全的物件傳遞模式
pub struct Compressor {
    level: u32,
    total_bytes: usize,
}

/// 建立壓縮器實例，回傳不透明指標。
/// 呼叫方必須以 `mylib_compressor_free` 釋放。
#[no_mangle]
pub extern "C" fn mylib_compressor_new(level: u32) -> *mut Compressor {
    let compressor = Box::new(Compressor {
        level: level.min(9), // zlib 壓縮等級 0-9
        total_bytes: 0,
    });
    Box::into_raw(compressor) // 所有權轉移給呼叫方
}

/// 透過控制碼查詢已處理的總 byte 數。
/// `handle` 為 null 時回傳 0。
#[no_mangle]
pub extern "C" fn mylib_compressor_total_bytes(handle: *const Compressor) -> usize {
    if handle.is_null() {
        return 0;
    }
    // 借用指標，不取得所有權
    let compressor = unsafe { &*handle };
    compressor.total_bytes
}

/// 釋放壓縮器實例。
/// 傳入 null 是安全的。只能對同一指標呼叫一次。
#[no_mangle]
pub extern "C" fn mylib_compressor_free(handle: *mut Compressor) {
    if !handle.is_null() {
        // from_raw 重建 Box，離開作用域時呼叫 Drop
        unsafe {
            let _ = Box::from_raw(handle);
        }
    }
}

// ===================================================================
// 測試
// ===================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compress_null_input() {
        let mut out = vec![0u8; 256];
        let mut out_len: usize = 0;
        let ret = mylib_compress(
            ptr::null(),
            0,
            out.as_mut_ptr(),
            out.len(),
            &mut out_len,
        );
        assert_eq!(ret, MYLIB_ERR_INVALID_ARG, "null 輸入應回傳 INVALID_ARG");
    }

    #[test]
    fn test_version_not_null() {
        let ptr = mylib_version();
        assert!(!ptr.is_null(), "版本字串不應為 null");
        let version = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap();
        assert_eq!(version, "0.1.0");
    }

    #[test]
    fn test_describe_round_trip() {
        let ptr = mylib_describe(MYLIB_OK);
        assert!(!ptr.is_null());
        let desc = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap();
        assert!(desc.contains("成功"), "應包含「成功」");
        mylib_free_string(ptr); // 正確釋放
    }

    #[test]
    fn test_opaque_handle_lifecycle() {
        // 建立 → 使用 → 釋放（完整生命週期）
        let handle = mylib_compressor_new(6);
        assert!(!handle.is_null(), "建立應成功");

        let bytes = mylib_compressor_total_bytes(handle);
        assert_eq!(bytes, 0, "初始應為 0");

        // 釋放
        mylib_compressor_free(handle);
        // 此後不得再使用 handle（use-after-free）
    }

    #[test]
    fn test_opaque_handle_null_safe() {
        // null 操作不應崩潰
        let bytes = mylib_compressor_total_bytes(ptr::null());
        assert_eq!(bytes, 0);
        mylib_compressor_free(ptr::null_mut()); // 安全的 no-op
    }

    #[test]
    fn test_compress_error_describes() {
        // 確認所有錯誤碼都有描述
        for code in [
            MYLIB_OK,
            MYLIB_ERR_INVALID_ARG,
            MYLIB_ERR_BUFFER_TOO_SMALL,
            MYLIB_ERR_COMPRESS_FAILED,
            MYLIB_ERR_PANIC,
            999, // 未知錯誤碼
        ] {
            let ptr = mylib_describe(code);
            assert!(!ptr.is_null(), "錯誤碼 {} 應有描述", code);
            mylib_free_string(ptr);
        }
    }
}
