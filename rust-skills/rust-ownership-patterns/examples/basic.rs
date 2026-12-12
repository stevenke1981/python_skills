// basic.rs — Move、Borrow、Copy 的基礎語意展示
// 這個範例展示 Rust 所有權系統的三個核心概念

fn main() {
    // ========================================
    // 1. Move 語意：所有權轉移
    // ========================================
    let s1 = String::from("hello");
    let s2 = s1; // s1 的所有權移動到 s2，s1 失效
    // println!("{s1}"); // 取消註解會觸發 E0382: borrow of moved value
    println!("s2 = {s2}"); // 只有 s2 可用

    // 函式呼叫也會轉移所有權
    let s3 = String::from("ownership moves here");
    takes_ownership(s3); // s3 的所有權轉移到函式內
    // println!("{s3}"); // 取消註解會觸發 E0382

    // ========================================
    // 2. Copy 語意：按位元複製
    // ========================================
    let x: i32 = 42;
    let y = x; // i32 實作了 Copy，所以是複製而非移動
    println!("x = {x}, y = {y}"); // 兩者皆可用

    let flag = true; // bool 也是 Copy 類型
    let flag2 = flag;
    println!("flag = {flag}, flag2 = {flag2}");

    // 元組內若全是 Copy 類型，元組本身也是 Copy
    let point = (3.0_f64, 4.0_f64);
    let point2 = point;
    println!("point = {:?}, point2 = {:?}", point, point2);

    // ========================================
    // 3. Immutable Borrow：只讀借用
    // ========================================
    let greeting = String::from("你好世界");
    let len = calculate_length(&greeting); // 借用，不轉移所有權
    println!("'{greeting}' 長度 = {len}"); // greeting 仍有效

    // 可同時有多個 immutable borrow
    let r1 = &greeting;
    let r2 = &greeting;
    println!("r1 = {r1}, r2 = {r2}"); // 合法：多個 &T 共存

    // ========================================
    // 4. Mutable Borrow：可變借用
    // ========================================
    let mut message = String::from("hello");
    change_message(&mut message); // 可變借用，允許修改
    println!("修改後: {message}"); // "hello, world!"

    // 不能同時有 mutable 和 immutable borrow
    // let r3 = &message;
    // let r4 = &mut message; // 取消註解會觸發 E0502
    // println!("{r3}");

    // ========================================
    // 5. 函式回傳所有權
    // ========================================
    let s4 = gives_ownership(); // 函式將所有權轉移給呼叫者
    println!("取得所有權: {s4}");

    let s5 = String::from("round trip");
    let s6 = takes_and_gives_back(s5); // s5 移入，回傳值移到 s6
    // println!("{s5}"); // s5 已失效
    println!("來回: {s6}");

    // ========================================
    // 6. Clone：顯式深拷貝
    // ========================================
    let original = String::from("需要保留原始值");
    let cloned = original.clone(); // 顯式複製 heap 資料
    println!("原始: {original}"); // 兩者皆可用
    println!("複製: {cloned}");
}

/// 取得字串所有權並消費它
fn takes_ownership(s: String) {
    println!("取得所有權: {s}");
    // 函式結束時 s 被 drop
}

/// 計算字串長度（借用，不取得所有權）
fn calculate_length(s: &str) -> usize {
    s.len()
    // s 是借用的引用，函式結束時不會 drop 原始值
}

/// 可變借用：修改呼叫者的字串
fn change_message(s: &mut String) {
    s.push_str(", world!");
}

/// 建立新字串並轉移所有權給呼叫者
fn gives_ownership() -> String {
    String::from("來自函式的字串")
}

/// 取得所有權後再歸還
fn takes_and_gives_back(s: String) -> String {
    s // 所有權轉移給呼叫者
}
