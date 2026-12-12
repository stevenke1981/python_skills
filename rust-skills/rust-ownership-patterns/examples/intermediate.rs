// intermediate.rs — Lifetime 標註、Struct 中的引用、Elision Rules
// 展示何時需要明確標註 lifetime 以及編譯器推斷規則

/// 文字摘錄：持有對原始文字的引用
/// 結構體包含引用時必須標註 lifetime 參數
#[derive(Debug)]
struct Excerpt<'a> {
    content: &'a str,    // 引用的生命週期為 'a
    page: u32,           // owned 欄位不需要 lifetime
}

impl<'a> Excerpt<'a> {
    /// 建立新的摘錄
    /// 輸入引用的 lifetime 與 struct 的 lifetime 參數一致
    fn new(content: &'a str, page: u32) -> Self {
        Self { content, page }
    }

    /// 回傳摘錄的第一個字
    /// Elision Rule #3：&self 的 lifetime 自動指派給回傳值
    /// 等價於 fn first_word<'b>(&'b self) -> &'b str
    fn first_word(&self) -> &str {
        self.content.split_whitespace().next().unwrap_or("")
    }

    /// 回傳內容長度
    /// 回傳非引用型別不需 lifetime 標註
    fn content_length(&self) -> usize {
        self.content.len()
    }

    /// 附加描述：示範回傳 owned type 避免 lifetime 問題
    fn summary(&self) -> String {
        format!("[p.{}] {}", self.page, self.content)
    }
}

/// 回傳兩個字串切片中較長的那個
/// 需要明確標註 lifetime，因為編譯器無法判斷回傳值來自哪個參數
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

/// 只使用第一個參數：回傳值的 lifetime 只需綁定到 x
/// y 的 lifetime 與回傳值無關
fn first_arg<'a>(x: &'a str, _y: &str) -> &'a str {
    x
}

/// Elision Rule #1 & #2：單一引用輸入，自動推斷
/// 等價於 fn first_char<'a>(s: &'a str) -> &'a str
fn first_char(s: &str) -> &str {
    &s[..1.min(s.len())]
}

/// 多個 lifetime 參數的進階情況
/// 'a 和 'b 是獨立的 lifetime，回傳值使用 'a
#[allow(dead_code)]
fn complex_lifetimes<'a, 'b>(primary: &'a str, _secondary: &'b str) -> &'a str {
    primary
}

/// 帶有 lifetime bound 的泛型函式
/// T: 'a 表示 T 中的任何引用都必須活過 'a
fn print_with_lifetime<'a, T: std::fmt::Display + 'a>(item: &'a T) {
    println!("值: {item}");
}

/// 靜態 lifetime：值存活於整個程式執行期間
/// 字串字面量自動為 'static
fn static_str() -> &'static str {
    "我是 static lifetime 的字串字面量"
}

/// 展示 lifetime 與迭代器的結合
struct Words<'a> {
    source: &'a str,
    position: usize,
}

impl<'a> Words<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            position: 0,
        }
    }
}

impl<'a> Iterator for Words<'a> {
    type Item = &'a str; // 迭代產出的元素 lifetime 與 source 一致

    fn next(&mut self) -> Option<Self::Item> {
        // 跳過前導空白
        let remaining = &self.source[self.position..];
        let trimmed_start = remaining.len() - remaining.trim_start().len();
        self.position += trimmed_start;

        let remaining = &self.source[self.position..];
        if remaining.is_empty() {
            return None;
        }

        // 找到下一個空白或到結尾
        let end = remaining.find(' ').unwrap_or(remaining.len());
        let word = &self.source[self.position..self.position + end];
        self.position += end;

        Some(word)
    }
}

fn main() {
    // === Struct 中的 Lifetime ===
    let novel = String::from("Call me Ishmael. Some years ago...");
    let excerpt = Excerpt::new(
        novel.split('.').next().unwrap(), // 引用 novel 的子切片
        1,
    );
    println!("摘錄: {:?}", excerpt);
    println!("第一個字: {}", excerpt.first_word());
    println!("內容長度: {}", excerpt.content_length());
    println!("摘要: {}", excerpt.summary());

    // === longest 函式 ===
    let string1 = String::from("long string is long");
    let result;
    {
        let string2 = String::from("xyz");
        // 回傳值的 lifetime 是兩個參數 lifetime 的交集（較短者）
        result = longest(string1.as_str(), string2.as_str());
        println!("較長的: {result}");
    }
    // 注意：若將 println! 移到此處，且 result 引用的是 string2，
    // 則會因 string2 已離開 scope 而編譯失敗

    // === Elision 示範 ===
    let text = "Hello";
    let first = first_char(text); // 編譯器自動推斷 lifetime
    println!("第一個字元: {first}");

    let chosen = first_arg("保留這個", "忽略這個");
    println!("選擇: {chosen}");

    // === Static Lifetime ===
    let s: &'static str = static_str();
    println!("{s}");

    // === Lifetime + 泛型 ===
    let num = 42;
    print_with_lifetime(&num);

    let msg = String::from("泛型 lifetime");
    print_with_lifetime(&msg);

    // === 自訂迭代器中的 Lifetime ===
    let sentence = "Rust ownership is powerful";
    let words = Words::new(sentence);
    let collected: Vec<&str> = words.collect();
    println!("分詞結果: {:?}", collected);
}
