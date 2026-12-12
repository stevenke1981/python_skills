// basic.rs — extern "C" 函式 + CString 安全轉換 + #[repr(C)] struct
//
// 編譯方式（產出動態函式庫）：
//   rustc --crate-type cdylib basic.rs -o libbasic.so   (Linux)
//   rustc --crate-type cdylib basic.rs -o basic.dll     (Windows)
//
// C 端呼叫時鏈結此函式庫即可使用下列函式。

use std::ffi::{CStr, CString};
use std::os::raw::c_char;

// =============================
// #[repr(C)] 結構體：保證記憶體佈局與 C 一致
// =============================

/// 二維點座標，與 C 的 `struct Point { double x; double y; }` 完全相容
#[repr(C)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// 矩形，由兩個對角點定義
#[repr(C)]
pub struct Rect {
    pub top_left: Point,
    pub bottom_right: Point,
}

// =============================
// extern "C" 匯出函式
// =============================

/// 計算兩點之間的歐幾里得距離
#[no_mangle]
pub extern "C" fn point_distance(a: &Point, b: &Point) -> f64 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}

/// 計算矩形面積（取絕對值，容許座標順序不同）
#[no_mangle]
pub extern "C" fn rect_area(r: &Rect) -> f64 {
    let width = (r.top_left.x - r.bottom_right.x).abs();
    let height = (r.top_left.y - r.bottom_right.y).abs();
    width * height
}

// =============================
// CString 安全轉換：配置 / 借用 / 釋放
// =============================

/// 從 C 字串建立問候訊息，回傳新配置的 C 字串指標。
///
/// # 安全契約
/// - `name` 必須是有效的以 null 結尾的 C 字串，或為 null
/// - 呼叫方**必須**以 `greeting_free` 釋放回傳的指標
/// - 回傳 null 表示輸入無效或含非法 UTF-8
#[no_mangle]
pub extern "C" fn greeting_new(name: *const c_char) -> *mut c_char {
    // 空指標防禦：不解引用 null
    if name.is_null() {
        return std::ptr::null_mut();
    }

    // 安全地借用 C 字串（CStr 不取得所有權）
    let c_str = unsafe { CStr::from_ptr(name) };

    // 轉為 Rust &str，處理非法 UTF-8
    let name_str = match c_str.to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };

    // 建立問候訊息
    let message = format!("你好, {}! 歡迎使用 Rust FFI。", name_str);

    // 轉為 CString 並轉移所有權給呼叫方
    // into_raw() 消費 CString，呼叫方須負責釋放
    match CString::new(message) {
        Ok(cs) => cs.into_raw(),
        Err(_) => std::ptr::null_mut(), // 訊息中包含 null byte（理論上不會）
    }
}

/// 釋放由 `greeting_new` 配置的 C 字串。
///
/// # 安全契約
/// - `ptr` 必須是 `greeting_new` 回傳的指標，且只能釋放一次
/// - 傳入 null 是安全的（no-op）
#[no_mangle]
pub extern "C" fn greeting_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        // from_raw() 重建 CString 並在離開作用域時自動釋放
        unsafe {
            let _ = CString::from_raw(ptr);
        }
    }
}

/// 計算 C 字串的 UTF-8 字元數（非 byte 數）。
/// 輸入無效時回傳 -1。
#[no_mangle]
pub extern "C" fn utf8_char_count(s: *const c_char) -> i64 {
    if s.is_null() {
        return -1;
    }
    let c_str = unsafe { CStr::from_ptr(s) };
    match c_str.to_str() {
        Ok(rs) => rs.chars().count() as i64,
        Err(_) => -1,
    }
}

// =============================
// 簡易測試（cargo test 可執行）
// =============================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_point_distance() {
        let a = Point { x: 0.0, y: 0.0 };
        let b = Point { x: 3.0, y: 4.0 };
        let dist = point_distance(&a, &b);
        assert!((dist - 5.0).abs() < 1e-10, "距離應為 5.0");
    }

    #[test]
    fn test_rect_area() {
        let r = Rect {
            top_left: Point { x: 0.0, y: 10.0 },
            bottom_right: Point { x: 5.0, y: 0.0 },
        };
        let area = rect_area(&r);
        assert!((area - 50.0).abs() < 1e-10, "面積應為 50.0");
    }

    #[test]
    fn test_greeting_round_trip() {
        let name = CString::new("世界").unwrap();
        let ptr = greeting_new(name.as_ptr());
        assert!(!ptr.is_null(), "回傳不應為 null");

        // 將回傳值轉回 Rust 字串驗證
        let result = unsafe { CStr::from_ptr(ptr) };
        let text = result.to_str().unwrap();
        assert!(text.contains("世界"), "應包含輸入名稱");

        // 釋放記憶體
        greeting_free(ptr);
    }

    #[test]
    fn test_greeting_null_input() {
        // null 輸入應安全回傳 null
        let ptr = greeting_new(std::ptr::null());
        assert!(ptr.is_null(), "null 輸入應回傳 null");
    }

    #[test]
    fn test_utf8_char_count() {
        let s = CString::new("哈囉Rust").unwrap();
        let count = utf8_char_count(s.as_ptr());
        assert_eq!(count, 6, "「哈囉Rust」有 6 個字元");
    }
}
