// basic.rs — 最小可運行的 Rust binary 範例
//
// 建立方式：cargo new hello-rust
// 執行方式：cargo run
//
// 對應的 Cargo.toml：
// [package]
// name = "hello-rust"
// version = "0.1.0"
// edition = "2024"

/// 程式進入點
fn main() {
    // 使用 println! 巨集輸出歡迎訊息
    let app_name = "hello-rust";
    let version = env!("CARGO_PKG_VERSION"); // 編譯期讀取 Cargo.toml 的版本號
    println!("歡迎使用 {} v{}", app_name, version);

    // 示範基本的變數綁定與型別推導
    let numbers = vec![1, 2, 3, 4, 5];

    // 使用 iterator 計算總和
    let sum: i32 = numbers.iter().sum();
    println!("數列 {:?} 的總和為 {}", numbers, sum);

    // 示範 pattern matching
    match sum {
        // 匹配具體值
        15 => println!("總和正好是 15"),
        // 匹配範圍
        1..=10 => println!("總和在 1 到 10 之間"),
        // 其餘情況
        other => println!("總和為其他值: {}", other),
    }
}
