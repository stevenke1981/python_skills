// =============================================================================
// rust-prompt-templates — 基礎範例
// 展示使用「類別 1：程式碼生成」prompt 模板的產出結果
// =============================================================================

// ---------------------------------------------------------------------------
// 範例 1：使用 Template 1.1「從規格生成 Rust 結構體」的產出
//
// 使用的 Prompt：
//   結構體名稱：Task
//   欄位：id: u64, title: String, completed: bool, priority: Priority
//   derives：Debug, Clone, PartialEq
//   traits：Display
//   約束：title 不可為空字串，priority 預設為 Normal
// ---------------------------------------------------------------------------

use std::fmt;

/// 任務優先級列舉
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    /// 低優先級
    Low,
    /// 一般優先級
    Normal,
    /// 高優先級
    High,
    /// 緊急
    Critical,
}

impl Default for Priority {
    fn default() -> Self {
        Priority::Normal
    }
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Priority::Low => write!(f, "低"),
            Priority::Normal => write!(f, "一般"),
            Priority::High => write!(f, "高"),
            Priority::Critical => write!(f, "緊急"),
        }
    }
}

/// 任務建立時的驗證錯誤
#[derive(Debug, Clone, PartialEq)]
pub enum TaskError {
    /// 標題不可為空
    EmptyTitle,
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaskError::EmptyTitle => write!(f, "任務標題不可為空"),
        }
    }
}

impl std::error::Error for TaskError {}

/// 代表一個待辦任務
///
/// 每個任務擁有唯一的 `id`、標題、完成狀態與優先級。
/// 建立時會驗證標題不為空。
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    /// 任務唯一識別碼
    pub id: u64,
    /// 任務標題（不可為空）
    pub title: String,
    /// 是否已完成
    pub completed: bool,
    /// 優先級（預設為 Normal）
    pub priority: Priority,
}

impl Task {
    /// 建立新任務
    ///
    /// # Arguments
    /// * `id` - 任務識別碼
    /// * `title` - 任務標題，不可為空
    ///
    /// # Errors
    /// 若 `title` 為空字串則回傳 `TaskError::EmptyTitle`
    pub fn new(id: u64, title: impl Into<String>) -> Result<Self, TaskError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(TaskError::EmptyTitle);
        }
        Ok(Self {
            id,
            title,
            completed: false,
            priority: Priority::default(),
        })
    }

    /// 設定優先級（Builder 風格）
    pub fn with_priority(mut self, priority: Priority) -> Self {
        self.priority = priority;
        self
    }

    /// 標記任務為已完成
    pub fn complete(&mut self) {
        self.completed = true;
    }
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let status = if self.completed { "✓" } else { "○" };
        write!(f, "[{}] #{} {} ({})", status, self.id, self.title, self.priority)
    }
}

// ---------------------------------------------------------------------------
// 範例 2：使用 Template 2.1「解讀編譯錯誤」的思路
//
// 假設場景：初學者寫出以下程式碼遭遇 borrow checker 錯誤
//   let mut names = vec!["Alice", "Bob"];
//   let first = &names[0];
//   names.push("Charlie");  // ← 編譯錯誤 E0502
//   println!("{}", first);
//
// AI 分析結果：names.push() 需要 &mut names，但 first 仍持有 &names
// 修復方案：在 push 之前使用完 first，或用索引代替引用
// ---------------------------------------------------------------------------

/// 展示修復 borrow checker 錯誤後的正確版本
fn borrow_checker_fixed_example() {
    let mut names = vec!["Alice", "Bob"];

    // 方案 1：在可變借用前完成不可變借用的使用
    let first = names[0]; // &str 是 Copy，這裡得到副本而非借用
    println!("第一個名字：{first}");
    names.push("Charlie");

    // 方案 2：用作用域限制不可變借用的生命週期
    {
        let all = &names;
        println!("全部名字：{all:?}");
    } // all 的借用在此結束
    names.push("Dave"); // 現在可以安全地可變借用
    println!("最終名單：{names:?}");
}

// ---------------------------------------------------------------------------
// 範例 3：使用 Template 7.1「生成單元測試」的產出
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // --- Task::new 正常路徑 ---

    #[test]
    fn should_create_task_when_title_is_valid() {
        let task = Task::new(1, "寫文件").unwrap();
        assert_eq!(task.id, 1);
        assert_eq!(task.title, "寫文件");
        assert!(!task.completed);
        assert_eq!(task.priority, Priority::Normal);
    }

    #[test]
    fn should_set_priority_when_using_builder() {
        let task = Task::new(2, "修 Bug")
            .unwrap()
            .with_priority(Priority::Critical);
        assert_eq!(task.priority, Priority::Critical);
    }

    // --- Task::new 錯誤路徑 ---

    #[test]
    fn should_fail_when_title_is_empty() {
        let result = Task::new(1, "");
        assert_eq!(result, Err(TaskError::EmptyTitle));
    }

    #[test]
    fn should_fail_when_title_is_only_whitespace() {
        let result = Task::new(1, "   ");
        assert_eq!(result, Err(TaskError::EmptyTitle));
    }

    // --- Task::complete ---

    #[test]
    fn should_mark_task_completed() {
        let mut task = Task::new(1, "部署").unwrap();
        assert!(!task.completed);
        task.complete();
        assert!(task.completed);
    }

    // --- Display ---

    #[test]
    fn should_display_uncompleted_task() {
        let task = Task::new(1, "測試").unwrap();
        assert_eq!(format!("{task}"), "[○] #1 測試 (一般)");
    }

    #[test]
    fn should_display_completed_task() {
        let mut task = Task::new(1, "測試").unwrap();
        task.complete();
        assert_eq!(format!("{task}"), "[✓] #1 測試 (一般)");
    }
}

fn main() {
    // 基礎範例：建立任務並展示
    let task = Task::new(1, "學習 Rust Prompt Templates")
        .expect("有效的標題")
        .with_priority(Priority::High);

    println!("{task}");

    // 展示 borrow checker 修復範例
    borrow_checker_fixed_example();
}
