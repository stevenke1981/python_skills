// rust-testing / examples / basic.rs
// 基礎測試範例：#[test]、assert 系列、#[should_panic]、Result 回傳模式

// ============================================================
// 被測函式
// ============================================================

/// 計算兩數之和（示範最簡單的純函式測試）
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// 安全除法——除數為零時回傳錯誤
pub fn safe_divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        return Err("除數不可為零".into());
    }
    Ok(a / b)
}

/// 將字串轉為大寫，空字串時 panic
pub fn to_upper_or_panic(s: &str) -> String {
    if s.is_empty() {
        panic!("輸入字串不可為空");
    }
    s.to_uppercase()
}

/// 判斷是否為偶數
pub fn is_even(n: i32) -> bool {
    n % 2 == 0
}

/// 在 vec 中搜尋目標值，回傳索引
pub fn find_index(haystack: &[i32], needle: i32) -> Option<usize> {
    haystack.iter().position(|&x| x == needle)
}

// ============================================================
// 測試模組
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    // ----------------------------------------------------------
    // 1. 基本 assert_eq! / assert_ne!
    // ----------------------------------------------------------

    #[test]
    fn test_add_positive() {
        // 最基本的相等斷言
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn test_add_negative() {
        // 負數相加
        assert_eq!(add(-1, -1), -2);
    }

    #[test]
    fn test_add_not_equal() {
        // 確認不相等
        assert_ne!(add(2, 2), 5);
    }

    // ----------------------------------------------------------
    // 2. assert! 布林斷言 + 自訂錯誤訊息
    // ----------------------------------------------------------

    #[test]
    fn test_is_even() {
        assert!(is_even(4), "4 應該是偶數");
        assert!(!is_even(7), "7 不應該是偶數");
    }

    #[test]
    fn test_add_result_positive() {
        let result = add(1, 2);
        assert!(result > 0, "結果應為正數，實際: {result}");
    }

    // ----------------------------------------------------------
    // 3. #[should_panic] — 驗證 panic 行為
    // ----------------------------------------------------------

    #[test]
    #[should_panic(expected = "輸入字串不可為空")]
    fn test_to_upper_empty_panics() {
        // 空字串應觸發 panic，且訊息需包含 expected 子字串
        to_upper_or_panic("");
    }

    #[test]
    fn test_to_upper_normal() {
        // 正常輸入不會 panic
        assert_eq!(to_upper_or_panic("hello"), "HELLO");
    }

    // ----------------------------------------------------------
    // 4. Result<(), E> 回傳模式 — 用 ? 取代 unwrap
    // ----------------------------------------------------------

    #[test]
    fn test_safe_divide_ok() -> Result<(), String> {
        let val = safe_divide(10.0, 2.0)?;
        assert_eq!(val, 5.0);
        Ok(())
    }

    #[test]
    fn test_safe_divide_by_zero() {
        // 驗證錯誤情境
        let err = safe_divide(1.0, 0.0).unwrap_err();
        assert_eq!(err, "除數不可為零");
    }

    // ----------------------------------------------------------
    // 5. Option 測試模式
    // ----------------------------------------------------------

    #[test]
    fn test_find_index_found() {
        assert_eq!(find_index(&[10, 20, 30], 20), Some(1));
    }

    #[test]
    fn test_find_index_not_found() {
        assert_eq!(find_index(&[10, 20, 30], 99), None);
    }

    #[test]
    fn test_find_index_empty_slice() {
        // 空切片永遠找不到
        assert_eq!(find_index(&[], 1), None);
    }

    // ----------------------------------------------------------
    // 6. #[ignore] — 標記耗時測試，預設不執行
    // ----------------------------------------------------------

    #[test]
    #[ignore = "此測試需要外部服務，僅在 CI 中用 --ignored 執行"]
    fn test_external_service() {
        // 模擬耗時外部呼叫
        std::thread::sleep(std::time::Duration::from_secs(5));
        assert!(true);
    }

    // ----------------------------------------------------------
    // 7. 測試 helper 函式（不需要 #[test]）
    // ----------------------------------------------------------

    /// 產生測試用的 vec
    fn sample_vec() -> Vec<i32> {
        vec![1, 2, 3, 4, 5]
    }

    #[test]
    fn test_with_helper() {
        let data = sample_vec();
        assert_eq!(data.len(), 5);
        assert_eq!(find_index(&data, 3), Some(2));
    }
}

// ============================================================
// main 函式（讓此檔案可直接 rustc 編譯，但主要用途是 cargo test）
// ============================================================
fn main() {
    println!("請用 cargo test 執行測試");
}
