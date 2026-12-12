// basic.rs — Rust 效能基礎：Iterator chain / #[inline] / String 預分配
//
// 編譯：rustc -O basic.rs -o basic && ./basic
// 或：cargo run --release --example basic

// ============================================================
// 範例 1：Iterator chain vs 手動迴圈
// ============================================================

/// 使用 iterator chain 計算偶數平方和（宣告式）
fn sum_even_squares_iter(data: &[i64]) -> i64 {
    data.iter()
        .filter(|&&x| x % 2 == 0)   // 篩選偶數
        .map(|&x| x * x)             // 計算平方
        .sum()                        // 加總
}

/// 使用手動迴圈計算偶數平方和（命令式）
/// 在 release 模式下，兩者產生幾乎相同的機器碼
fn sum_even_squares_loop(data: &[i64]) -> i64 {
    let mut sum: i64 = 0;
    for &x in data {
        if x % 2 == 0 {
            sum += x * x;
        }
    }
    sum
}

// ============================================================
// 範例 2：#[inline] 跨 crate 小函式
// ============================================================

/// 跨 crate 的小型工具函式 — 標記 #[inline] 確保內聯
#[inline]
pub fn is_power_of_two(n: u64) -> bool {
    n != 0 && (n & (n - 1)) == 0
}

/// 熱路徑的微小運算 — 強制內聯（謹慎使用）
#[inline(always)]
fn fast_hash_mix(mut x: u64) -> u64 {
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51afd7ed558ccd);
    x ^= x >> 33;
    x
}

// ============================================================
// 範例 3：String 效能優化
// ============================================================

/// 錯誤做法：每次迭代都建立新 String
fn join_slow(items: &[&str]) -> String {
    let mut result = String::new();
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            result.push_str(", "); // 可能觸發多次 realloc
        }
        result.push_str(item);
    }
    result
}

/// 正確做法：預估容量 + 一次性配置
fn join_fast(items: &[&str]) -> String {
    // 預估所需容量：所有元素長度 + 分隔符長度
    let total_len: usize = items.iter().map(|s| s.len()).sum::<usize>()
        + items.len().saturating_sub(1) * 2; // ", " 每個佔 2 bytes

    let mut result = String::with_capacity(total_len);
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            result.push_str(", ");
        }
        result.push_str(item);
    }
    result
}

/// 使用 Cow 避免不必要的配置
use std::borrow::Cow;

fn normalize_whitespace(input: &str) -> Cow<'_, str> {
    if input.contains('\t') {
        // 有 tab：需要替換，產生新 String
        Cow::Owned(input.replace('\t', "    "))
    } else {
        // 無 tab：直接借用，零配置
        Cow::Borrowed(input)
    }
}

// ============================================================
// 範例 4：Vec 預分配
// ============================================================

/// 錯誤做法：不預分配，導致多次 realloc
fn collect_squares_slow(n: usize) -> Vec<u64> {
    let mut v = Vec::new(); // 初始容量為 0
    for i in 0..n {
        v.push((i as u64) * (i as u64)); // 每次超過容量就 realloc
    }
    v
}

/// 正確做法：已知大小時預分配
fn collect_squares_fast(n: usize) -> Vec<u64> {
    let mut v = Vec::with_capacity(n); // 一次性配置
    for i in 0..n {
        v.push((i as u64) * (i as u64)); // 不再 realloc
    }
    v
}

/// 最簡做法：使用 iterator collect（自動推導容量）
fn collect_squares_idiomatic(n: usize) -> Vec<u64> {
    (0..n as u64).map(|i| i * i).collect() // collect 會呼叫 size_hint 預分配
}

fn main() {
    // 驗證 iterator vs loop 結果一致
    let data: Vec<i64> = (1..=100).collect();
    let r1 = sum_even_squares_iter(&data);
    let r2 = sum_even_squares_loop(&data);
    assert_eq!(r1, r2);
    println!("偶數平方和: {r1}");

    // 驗證 inline 函式
    assert!(is_power_of_two(256));
    assert!(!is_power_of_two(255));
    println!("256 是 2 的冪: {}", is_power_of_two(256));
    println!("fast_hash_mix(42) = {}", fast_hash_mix(42));

    // 驗證 String 優化
    let items = vec!["Rust", "is", "fast"];
    let s1 = join_slow(&items);
    let s2 = join_fast(&items);
    assert_eq!(s1, s2);
    println!("join 結果: {s2}");

    // 驗證 Cow
    let no_tab = normalize_whitespace("hello world");
    let has_tab = normalize_whitespace("hello\tworld");
    println!("Cow 借用: {no_tab}");
    println!("Cow 擁有: {has_tab}");

    // 驗證 Vec 預分配
    let v1 = collect_squares_slow(10);
    let v2 = collect_squares_fast(10);
    let v3 = collect_squares_idiomatic(10);
    assert_eq!(v1, v2);
    assert_eq!(v2, v3);
    println!("平方數列: {v3:?}");
}
