// Rust 錯誤處理基礎：Result 與 Option 的核心用法
// Edition: 2024

use std::num::ParseIntError;

/// 解析字串為正整數
/// 展示 map_err 與 ? 運算子搭配使用
fn parse_positive(s: &str) -> Result<u32, String> {
    // parse() 回傳 Result<i64, ParseIntError>
    // map_err 將 ParseIntError 轉為 String
    let n: i64 = s.parse().map_err(|e: ParseIntError| e.to_string())?;
    if n > 0 {
        Ok(n as u32)
    } else {
        Err(format!("預期正整數，但得到 {n}"))
    }
}

/// 安全取得切片的第一個元素
/// 展示 Option -> Result 的轉換
fn first_element(data: &[i32]) -> Result<i32, &'static str> {
    // .first() 回傳 Option<&i32>
    // .copied() 將 Option<&i32> 轉為 Option<i32>
    // .ok_or() 將 Option 轉為 Result
    data.first().copied().ok_or("陣列為空")
}

/// 尋找切片中第一個偶數
/// 展示 Option 的鏈式操作
fn first_even(data: &[i32]) -> Option<i32> {
    // .iter().find() 回傳 Option<&i32>
    // .copied() 轉為 Option<i32>
    data.iter().find(|&&x| x % 2 == 0).copied()
}

/// 展示 unwrap_or 系列方法的安全用法
fn safe_access_demo() {
    let numbers = vec![10, 20, 30];

    // unwrap_or: 提供靜態預設值
    let val = numbers.get(5).copied().unwrap_or(0);
    println!("索引 5 的值（預設 0）: {val}");

    // unwrap_or_default: 使用型別的 Default 值
    let empty: Vec<i32> = vec![];
    let val = empty.first().copied().unwrap_or_default();
    println!("空陣列第一個元素（Default）: {val}");

    // unwrap_or_else: 延遲計算預設值（效能更好）
    let val = numbers.get(99).copied().unwrap_or_else(|| {
        // 只在 None 時才執行這個閉包
        println!("  計算備用值...");
        -1
    });
    println!("索引 99 的值（延遲預設）: {val}");
}

/// 展示 Result 的鏈式組合方法
fn result_combinators_demo() {
    // map: 轉換 Ok 值，保留 Err
    let doubled = parse_positive("21").map(|n| n * 2);
    println!("21 的兩倍: {doubled:?}"); // Ok(42)

    // and_then: 串接可能失敗的操作
    let chained = parse_positive("10")
        .and_then(|n| {
            if n <= 100 {
                Ok(n)
            } else {
                Err("數字超過 100".into())
            }
        });
    println!("鏈式結果: {chained:?}"); // Ok(10)

    // or_else: 錯誤時嘗試替代方案
    let fallback = parse_positive("abc")
        .or_else(|_| parse_positive("42"));
    println!("備援解析: {fallback:?}"); // Ok(42)
}

/// 展示 Option 與 Result 之間的轉換
fn conversion_demo() {
    // Option -> Result
    let opt: Option<i32> = Some(42);
    let res: Result<i32, &str> = opt.ok_or("值不存在");
    println!("Some -> Result: {res:?}"); // Ok(42)

    let none: Option<i32> = None;
    let res: Result<i32, &str> = none.ok_or("值不存在");
    println!("None -> Result: {res:?}"); // Err("值不存在")

    // Result -> Option
    let ok_val: Result<i32, &str> = Ok(10);
    let opt = ok_val.ok(); // Some(10)，丟棄錯誤資訊
    println!("Ok -> Option: {opt:?}");

    let err_val: Result<i32, &str> = Err("失敗");
    let opt = err_val.ok(); // None
    println!("Err -> Option: {opt:?}");
}

fn main() {
    println!("=== Result match 處理 ===");
    match parse_positive("42") {
        Ok(n) => println!("解析成功: {n}"),
        Err(e) => eprintln!("解析失敗: {e}"),
    }

    match parse_positive("-5") {
        Ok(n) => println!("解析成功: {n}"),
        Err(e) => eprintln!("解析失敗: {e}"),
    }

    println!("\n=== first_element ===");
    let data = [10, 20, 30];
    println!("第一個元素: {:?}", first_element(&data));
    println!("空陣列: {:?}", first_element(&[]));

    println!("\n=== first_even ===");
    let odds = [1, 3, 5, 7];
    let mixed = [1, 4, 6, 9];
    println!("全奇數: {:?}", first_even(&odds)); // None
    println!("混合: {:?}", first_even(&mixed));   // Some(4)

    println!("\n=== 安全存取 ===");
    safe_access_demo();

    println!("\n=== Result 組合器 ===");
    result_combinators_demo();

    println!("\n=== Option/Result 轉換 ===");
    conversion_demo();
}
