// advanced.rs — Workspace 多 crate 專案範例
//
// 展示 workspace 架構中的核心模式：
// - core crate：定義 domain model 與 trait 介面
// - infra crate：實作 trait（如 InMemory 儲存）
// - api crate：組裝各層並啟動服務
//
// 在真實 workspace 中，每個模組對應獨立 crate：
//   crates/core/src/lib.rs   → mod core_domain
//   crates/infra/src/lib.rs  → mod infra
//   crates/api/src/main.rs   → 主程式
//
// Workspace Cargo.toml：
// [workspace]
// resolver = "2"
// members = ["crates/*"]
//
// [workspace.package]
// edition = "2024"
// rust-version = "1.85"
//
// [workspace.dependencies]
// anyhow = "1.0"
// thiserror = "2.0"

// ========================================
// crates/core — 核心領域層（零外部依賴）
// ========================================
mod core_domain {
    use std::fmt;

    /// 領域模型：任務項目
    #[derive(Debug, Clone, PartialEq)]
    pub struct Task {
        pub id: u64,
        pub title: String,
        pub completed: bool,
    }

    impl Task {
        /// 建立新的未完成任務
        pub fn new(id: u64, title: impl Into<String>) -> Self {
            Self {
                id,
                title: title.into(),
                completed: false,
            }
        }

        /// 標記任務為已完成，回傳新的 Task（不可變模式）
        pub fn complete(&self) -> Self {
            Self {
                completed: true,
                ..self.clone()
            }
        }
    }

    impl fmt::Display for Task {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            // 根據完成狀態顯示不同標記
            let status = if self.completed { "✓" } else { "○" };
            write!(f, "[{}] #{}: {}", status, self.id, self.title)
        }
    }

    /// 任務倉儲 trait — 定義資料存取介面
    /// 所有 infra 實作必須滿足此 trait
    pub trait TaskRepository: Send + Sync {
        /// 取得所有任務
        fn find_all(&self) -> anyhow::Result<Vec<Task>>;
        /// 根據 ID 查詢任務
        fn find_by_id(&self, id: u64) -> anyhow::Result<Option<Task>>;
        /// 新增任務，回傳含 ID 的任務
        fn create(&self, title: String) -> anyhow::Result<Task>;
        /// 更新任務狀態
        fn update(&self, task: &Task) -> anyhow::Result<()>;
        /// 刪除任務
        fn delete(&self, id: u64) -> anyhow::Result<bool>;
    }

    /// 應用程式服務：業務邏輯封裝
    /// 接受任何實作 TaskRepository trait 的具體型別
    pub struct TaskService<R: TaskRepository> {
        repo: R,
    }

    impl<R: TaskRepository> TaskService<R> {
        /// 注入 repository 建立服務實例
        pub fn new(repo: R) -> Self {
            Self { repo }
        }

        /// 列出所有任務
        pub fn list_tasks(&self) -> anyhow::Result<Vec<Task>> {
            self.repo.find_all()
        }

        /// 新增任務
        pub fn add_task(&self, title: String) -> anyhow::Result<Task> {
            // 驗證標題不為空
            if title.trim().is_empty() {
                anyhow::bail!("任務標題不可為空");
            }
            self.repo.create(title)
        }

        /// 完成指定任務
        pub fn complete_task(&self, id: u64) -> anyhow::Result<Task> {
            // 查詢任務是否存在
            let task = self
                .repo
                .find_by_id(id)?
                .ok_or_else(|| anyhow::anyhow!("找不到 ID 為 {} 的任務", id))?;

            // 建立已完成的新任務（不可變模式）
            let completed = task.complete();
            self.repo.update(&completed)?;
            Ok(completed)
        }

        /// 刪除指定任務
        pub fn remove_task(&self, id: u64) -> anyhow::Result<bool> {
            self.repo.delete(id)
        }
    }
}

// ========================================
// crates/infra — 基礎設施層（實作 trait）
// ========================================
mod infra {
    use super::core_domain::{Task, TaskRepository};
    use std::sync::Mutex;

    /// InMemory 實作：使用 Mutex<Vec<Task>> 作為儲存後端
    /// 適用於開發測試，生產環境可替換為資料庫實作
    pub struct InMemoryTaskRepo {
        // 內部使用 Mutex 保護共享狀態
        tasks: Mutex<Vec<Task>>,
        // 自增 ID 計數器
        next_id: Mutex<u64>,
    }

    impl InMemoryTaskRepo {
        /// 建立空的 InMemory 倉儲
        pub fn new() -> Self {
            Self {
                tasks: Mutex::new(Vec::new()),
                next_id: Mutex::new(1),
            }
        }
    }

    impl TaskRepository for InMemoryTaskRepo {
        fn find_all(&self) -> anyhow::Result<Vec<Task>> {
            // 取得鎖並複製所有任務
            let tasks = self.tasks.lock().map_err(|e| anyhow::anyhow!("{}", e))?;
            Ok(tasks.clone())
        }

        fn find_by_id(&self, id: u64) -> anyhow::Result<Option<Task>> {
            let tasks = self.tasks.lock().map_err(|e| anyhow::anyhow!("{}", e))?;
            // 使用 iterator 查找匹配的任務
            Ok(tasks.iter().find(|t| t.id == id).cloned())
        }

        fn create(&self, title: String) -> anyhow::Result<Task> {
            // 取得並遞增 ID
            let mut next_id = self.next_id.lock().map_err(|e| anyhow::anyhow!("{}", e))?;
            let id = *next_id;
            *next_id += 1;

            // 建立新任務並加入儲存
            let task = Task::new(id, title);
            let mut tasks = self.tasks.lock().map_err(|e| anyhow::anyhow!("{}", e))?;
            tasks.push(task.clone());
            Ok(task)
        }

        fn update(&self, task: &Task) -> anyhow::Result<()> {
            let mut tasks = self.tasks.lock().map_err(|e| anyhow::anyhow!("{}", e))?;
            // 尋找並替換匹配的任務
            if let Some(existing) = tasks.iter_mut().find(|t| t.id == task.id) {
                *existing = task.clone();
                Ok(())
            } else {
                anyhow::bail!("找不到 ID 為 {} 的任務", task.id)
            }
        }

        fn delete(&self, id: u64) -> anyhow::Result<bool> {
            let mut tasks = self.tasks.lock().map_err(|e| anyhow::anyhow!("{}", e))?;
            let original_len = tasks.len();
            // 保留不匹配的任務（等效於刪除匹配的）
            tasks.retain(|t| t.id != id);
            Ok(tasks.len() < original_len)
        }
    }
}

// ========================================
// crates/api — 應用程式入口（組裝各層）
// ========================================
fn main() -> anyhow::Result<()> {
    println!("=== Task Manager (Workspace 架構示範) ===\n");

    // 組裝：建立 InMemory 實作並注入服務層
    let repo = infra::InMemoryTaskRepo::new();
    let service = core_domain::TaskService::new(repo);

    // 新增幾筆任務
    let task1 = service.add_task("學習 Rust ownership".into())?;
    let task2 = service.add_task("設定 Cargo workspace".into())?;
    let task3 = service.add_task("撰寫單元測試".into())?;
    println!("已建立: {}", task1);
    println!("已建立: {}", task2);
    println!("已建立: {}", task3);

    // 完成第一個任務
    println!("\n--- 完成任務 #1 ---");
    let completed = service.complete_task(1)?;
    println!("已完成: {}", completed);

    // 列出所有任務
    println!("\n--- 所有任務 ---");
    for task in service.list_tasks()? {
        println!("  {}", task);
    }

    // 刪除任務
    println!("\n--- 刪除任務 #2 ---");
    let deleted = service.remove_task(2)?;
    println!("刪除結果: {}", if deleted { "成功" } else { "未找到" });

    // 列出剩餘任務
    println!("\n--- 剩餘任務 ---");
    for task in service.list_tasks()? {
        println!("  {}", task);
    }

    Ok(())
}

// ========================================
// 單元測試與整合測試
// ========================================
#[cfg(test)]
mod tests {
    use super::core_domain::*;
    use super::infra::InMemoryTaskRepo;

    #[test]
    fn test_task_creation() {
        // 驗證新任務預設為未完成
        let task = Task::new(1, "Test task");
        assert_eq!(task.id, 1);
        assert_eq!(task.title, "Test task");
        assert!(!task.completed);
    }

    #[test]
    fn test_task_complete_is_immutable() {
        // 驗證 complete() 回傳新物件，原物件不變
        let original = Task::new(1, "Original");
        let completed = original.complete();

        assert!(!original.completed); // 原物件不受影響
        assert!(completed.completed); // 新物件已完成
        assert_eq!(original.id, completed.id);
    }

    #[test]
    fn test_service_add_and_list() {
        // 測試透過 service 新增與列出任務
        let repo = InMemoryTaskRepo::new();
        let service = TaskService::new(repo);

        service.add_task("Task A".into()).unwrap();
        service.add_task("Task B".into()).unwrap();

        let tasks = service.list_tasks().unwrap();
        assert_eq!(tasks.len(), 2);
        assert_eq!(tasks[0].title, "Task A");
        assert_eq!(tasks[1].title, "Task B");
    }

    #[test]
    fn test_service_complete_task() {
        // 測試完成任務功能
        let repo = InMemoryTaskRepo::new();
        let service = TaskService::new(repo);

        service.add_task("My task".into()).unwrap();
        let completed = service.complete_task(1).unwrap();

        assert!(completed.completed);
        assert_eq!(completed.title, "My task");
    }

    #[test]
    fn test_service_reject_empty_title() {
        // 驗證空標題會被拒絕
        let repo = InMemoryTaskRepo::new();
        let service = TaskService::new(repo);

        let result = service.add_task("   ".into());
        assert!(result.is_err());
    }

    #[test]
    fn test_service_delete_task() {
        // 測試刪除任務
        let repo = InMemoryTaskRepo::new();
        let service = TaskService::new(repo);

        service.add_task("To be deleted".into()).unwrap();
        assert!(service.remove_task(1).unwrap());
        // 再次刪除應回傳 false
        assert!(!service.remove_task(1).unwrap());
    }

    #[test]
    fn test_service_complete_nonexistent() {
        // 完成不存在的任務應回傳錯誤
        let repo = InMemoryTaskRepo::new();
        let service = TaskService::new(repo);

        let result = service.complete_task(999);
        assert!(result.is_err());
    }
}
