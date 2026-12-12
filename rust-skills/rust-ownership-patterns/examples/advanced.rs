// advanced.rs — Rc/Arc/Cow/RefCell/Cell 進階所有權模式
// 展示共享所有權、寫時複製、內部可變性的實際應用

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex, RwLock};

// ============================================================
// 1. Rc + RefCell：單執行緒共享可變樹狀結構
// ============================================================

/// 樹節點：使用 Rc 共享子節點，RefCell 允許動態新增
#[derive(Debug)]
struct TreeNode {
    value: i32,
    children: RefCell<Vec<Rc<TreeNode>>>,
    parent: RefCell<Option<Rc<TreeNode>>>, // 弱引用更佳，此處簡化展示
}

impl TreeNode {
    /// 建立新的樹節點，回傳 Rc 包裝
    fn new(value: i32) -> Rc<Self> {
        Rc::new(Self {
            value,
            children: RefCell::new(vec![]),
            parent: RefCell::new(None),
        })
    }

    /// 新增子節點到父節點
    fn add_child(parent: &Rc<Self>, child: &Rc<Self>) {
        parent.children.borrow_mut().push(Rc::clone(child));
        // 設定子節點的父引用
        *child.parent.borrow_mut() = Some(Rc::clone(parent));
    }

    /// 遞迴計算節點總數
    fn count_nodes(node: &Rc<Self>) -> usize {
        let children = node.children.borrow();
        1 + children.iter().map(|c| Self::count_nodes(c)).sum::<usize>()
    }
}

fn demo_rc_refcell() {
    println!("=== Rc + RefCell 樹狀結構 ===");
    let root = TreeNode::new(1);
    let child_a = TreeNode::new(2);
    let child_b = TreeNode::new(3);
    let grandchild = TreeNode::new(4);

    TreeNode::add_child(&root, &child_a);
    TreeNode::add_child(&root, &child_b);
    TreeNode::add_child(&child_a, &grandchild);

    // Rc 引用計數展示
    println!("root 引用計數: {}", Rc::strong_count(&root));
    println!("child_a 引用計數: {}", Rc::strong_count(&child_a));
    println!("節點總數: {}", TreeNode::count_nodes(&root));
}

// ============================================================
// 2. Cell：輕量級內部可變性（限 Copy 型別）
// ============================================================

/// 計數器：使用 Cell 在不可變引用下追蹤存取次數
struct AccessCounter {
    data: String,
    access_count: Cell<u32>, // 即使 &self 也能修改
}

impl AccessCounter {
    fn new(data: &str) -> Self {
        Self {
            data: data.to_owned(),
            access_count: Cell::new(0),
        }
    }

    /// 讀取資料並增加存取計數
    /// 注意：只需 &self，不需 &mut self
    fn get_data(&self) -> &str {
        self.access_count.set(self.access_count.get() + 1);
        &self.data
    }

    fn access_count(&self) -> u32 {
        self.access_count.get()
    }
}

fn demo_cell() {
    println!("\n=== Cell 存取計數器 ===");
    let counter = AccessCounter::new("重要資料");
    // 多次讀取，計數器自動遞增
    println!("資料: {}", counter.get_data());
    println!("資料: {}", counter.get_data());
    println!("資料: {}", counter.get_data());
    println!("總存取次數: {}", counter.access_count());
}

// ============================================================
// 3. Cow：寫時複製最佳化
// ============================================================

/// 正規化路徑：避免不必要的記憶體配置
fn normalize_path(path: &str) -> Cow<'_, str> {
    if path.contains('\\') {
        // 需要修改：建立新字串
        Cow::Owned(path.replace('\\', "/"))
    } else {
        // 無需修改：直接借用原始字串
        Cow::Borrowed(path)
    }
}

/// 處理使用者輸入：去除前後空白（僅在需要時複製）
fn trim_input(input: &str) -> Cow<'_, str> {
    let trimmed = input.trim();
    if trimmed.len() == input.len() {
        Cow::Borrowed(input) // 沒有空白需要去除
    } else {
        Cow::Owned(trimmed.to_owned()) // 去除空白後建立新字串
    }
}

/// Cow 在集合中的應用：快取字串正規化結果
fn normalize_batch<'a>(inputs: &[&'a str]) -> Vec<Cow<'a, str>> {
    inputs.iter().map(|s| normalize_path(s)).collect()
}

fn demo_cow() {
    println!("\n=== Cow 寫時複製 ===");
    // 路徑正規化
    let unix_path = "/usr/local/bin";
    let win_path = "C:\\Users\\docs";
    let result1 = normalize_path(unix_path);
    let result2 = normalize_path(win_path);

    // 檢查是否真的避免了複製
    match &result1 {
        Cow::Borrowed(_) => println!("'{unix_path}' → 零複製 (Borrowed)"),
        Cow::Owned(s) => println!("'{unix_path}' → 已複製: {s}"),
    }
    match &result2 {
        Cow::Borrowed(_) => println!("'{win_path}' → 零複製"),
        Cow::Owned(s) => println!("'{win_path}' → 已複製: {s}"),
    }

    // 批次處理
    let paths = vec!["/home/user", "C:\\Windows", "/etc/config"];
    let normalized = normalize_batch(&paths);
    println!("批次結果: {:?}", normalized);

    // 輸入處理
    let clean = "no_spaces";
    let dirty = "  has spaces  ";
    println!("trim '{}' → {}", clean, trim_input(clean));
    println!("trim '{}' → '{}'", dirty, trim_input(dirty));
}

// ============================================================
// 4. Arc + Mutex/RwLock：多執行緒共享狀態
// ============================================================

/// 多執行緒共享設定：使用 Arc + RwLock（讀多寫少場景）
fn demo_arc_rwlock() {
    println!("\n=== Arc + RwLock 多執行緒共享 ===");
    let config: Arc<RwLock<HashMap<String, String>>> =
        Arc::new(RwLock::new(HashMap::new()));

    // 初始化設定
    {
        let mut cfg = config.write().unwrap();
        cfg.insert("host".into(), "localhost".into());
        cfg.insert("port".into(), "8080".into());
    }

    let mut handles = vec![];

    // 啟動多個讀取執行緒
    for i in 0..3 {
        let cfg = Arc::clone(&config);
        handles.push(std::thread::spawn(move || {
            let read_guard = cfg.read().unwrap(); // 多個讀取可並行
            println!(
                "Reader {i}: host={}",
                read_guard.get("host").unwrap()
            );
        }));
    }

    // 啟動一個寫入執行緒
    {
        let cfg = Arc::clone(&config);
        handles.push(std::thread::spawn(move || {
            let mut write_guard = cfg.write().unwrap(); // 寫入時獨佔
            write_guard.insert("debug".into(), "true".into());
            println!("Writer: 新增 debug=true");
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    // 驗證最終狀態
    let final_config = config.read().unwrap();
    println!("最終設定: {:?}", *final_config);
}

/// Arc + Mutex：多執行緒計數器
fn demo_arc_mutex() {
    println!("\n=== Arc + Mutex 多執行緒計數 ===");
    let counter = Arc::new(Mutex::new(0_u64));
    let mut handles = vec![];

    for _ in 0..10 {
        let cnt = Arc::clone(&counter);
        handles.push(std::thread::spawn(move || {
            let mut num = cnt.lock().unwrap(); // 取得互斥鎖
            *num += 1;
            // MutexGuard 在離開 scope 時自動解鎖
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("最終計數: {}", *counter.lock().unwrap());
}

// ============================================================
// 5. 實用模式：函式參數的所有權設計
// ============================================================

/// 接受 impl Into<String>：讓呼叫者決定是 move 還是 clone
struct Config {
    name: String,
    tags: Vec<String>,
}

impl Config {
    /// 使用 Into<String> 讓 API 更靈活
    /// 可接受 &str（會自動轉換）或 String（零成本 move）
    fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            tags: vec![],
        }
    }

    /// 使用 impl IntoIterator 接受任何可迭代集合
    fn with_tags(mut self, tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.tags = tags.into_iter().map(|t| t.into()).collect();
        self
    }
}

fn demo_ergonomic_api() {
    println!("\n=== 符合人體工學的 API 設計 ===");
    // 傳入 &str：自動轉換為 String
    let c1 = Config::new("app").with_tags(["web", "api"]);
    println!("Config: name={}, tags={:?}", c1.name, c1.tags);

    // 傳入 String：零成本 move，不複製
    let name = String::from("service");
    let c2 = Config::new(name); // name 被 move 進去
    println!("Config: name={}", c2.name);
}

fn main() {
    demo_rc_refcell();
    demo_cell();
    demo_cow();
    demo_arc_rwlock();
    demo_arc_mutex();
    demo_ergonomic_api();
}
