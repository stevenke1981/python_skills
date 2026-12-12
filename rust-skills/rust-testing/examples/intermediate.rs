// rust-testing / examples / intermediate.rs
// 中級測試範例：mockall trait mocking、proptest 屬性測試

// ============================================================
// 相依 crate（需在 Cargo.toml [dev-dependencies] 中加入）
// mockall = "0.13"
// proptest = "1.6"
// ============================================================

// ============================================================
// Part 1: mockall — Trait Mocking
// ============================================================

use mockall::automock;
use mockall::predicate::*;

/// 使用者資料儲存庫 trait
#[automock]
pub trait UserRepository {
    /// 依 ID 查詢使用者名稱
    fn find_name(&self, id: u64) -> Option<String>;

    /// 儲存使用者，回傳是否成功
    fn save(&self, id: u64, name: &str) -> Result<(), String>;
}

/// 通知服務 trait（示範多 trait mock 組合）
#[automock]
pub trait Notifier {
    fn send(&self, to: &str, message: &str) -> Result<(), String>;
}

// ----------------------------------------------------------
// 業務邏輯——依賴 trait 而非具體實作
// ----------------------------------------------------------

/// 問候使用者
pub fn greet_user(repo: &dyn UserRepository, id: u64) -> String {
    match repo.find_name(id) {
        Some(name) => format!("你好, {name}!"),
        None => "使用者不存在".into(),
    }
}

/// 註冊使用者並寄送通知
pub fn register_user(
    repo: &dyn UserRepository,
    notifier: &dyn Notifier,
    id: u64,
    name: &str,
) -> Result<String, String> {
    repo.save(id, name)?;
    notifier.send(name, "歡迎加入！")?;
    Ok(format!("已註冊: {name}"))
}

// ----------------------------------------------------------
// mockall 測試
// ----------------------------------------------------------

#[cfg(test)]
mod mock_tests {
    use super::*;

    #[test]
    fn test_greet_existing_user() {
        let mut mock_repo = MockUserRepository::new();

        // 設定期望：呼叫 find_name(42) 恰好一次，回傳 Some("Alice")
        mock_repo
            .expect_find_name()
            .with(eq(42))
            .times(1)
            .returning(|_| Some("Alice".into()));

        let result = greet_user(&mock_repo, 42);
        assert_eq!(result, "你好, Alice!");
    }

    #[test]
    fn test_greet_missing_user() {
        let mut mock_repo = MockUserRepository::new();

        // 任何 id 都回傳 None
        mock_repo
            .expect_find_name()
            .returning(|_| None);

        let result = greet_user(&mock_repo, 999);
        assert_eq!(result, "使用者不存在");
    }

    #[test]
    fn test_register_success() {
        let mut mock_repo = MockUserRepository::new();
        let mut mock_notifier = MockNotifier::new();

        // repo.save 成功
        mock_repo
            .expect_save()
            .with(eq(1), eq("Bob"))
            .times(1)
            .returning(|_, _| Ok(()));

        // notifier.send 成功
        mock_notifier
            .expect_send()
            .with(eq("Bob"), eq("歡迎加入！"))
            .times(1)
            .returning(|_, _| Ok(()));

        let result = register_user(&mock_repo, &mock_notifier, 1, "Bob");
        assert_eq!(result, Ok("已註冊: Bob".into()));
    }

    #[test]
    fn test_register_repo_failure() {
        let mut mock_repo = MockUserRepository::new();
        let mock_notifier = MockNotifier::new();
        // 不需設定 notifier 的期望——repo 失敗後不會呼叫 notifier

        mock_repo
            .expect_save()
            .returning(|_, _| Err("資料庫連線失敗".into()));

        let result = register_user(&mock_repo, &mock_notifier, 1, "Bob");
        assert_eq!(result, Err("資料庫連線失敗".into()));
    }

    #[test]
    fn test_register_notifier_failure() {
        let mut mock_repo = MockUserRepository::new();
        let mut mock_notifier = MockNotifier::new();

        // repo 成功
        mock_repo
            .expect_save()
            .returning(|_, _| Ok(()));

        // 通知失敗
        mock_notifier
            .expect_send()
            .returning(|_, _| Err("郵件伺服器無回應".into()));

        let result = register_user(&mock_repo, &mock_notifier, 1, "Bob");
        assert_eq!(result, Err("郵件伺服器無回應".into()));
    }
}

// ============================================================
// Part 2: proptest — 屬性測試
// ============================================================

/// 反轉切片
pub fn reverse<T: Clone>(xs: &[T]) -> Vec<T> {
    xs.iter().rev().cloned().collect()
}

/// 計算字串中非空白字元數量
pub fn count_non_whitespace(s: &str) -> usize {
    s.chars().filter(|c| !c.is_whitespace()).count()
}

/// 安全的整數加法（飽和加法，不 overflow）
pub fn saturating_add(a: i64, b: i64) -> i64 {
    a.saturating_add(b)
}

#[cfg(test)]
mod proptest_tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        // 屬性：反轉兩次 = 原始輸入（involution）
        #[test]
        fn test_reverse_involution(ref v in prop::collection::vec(any::<i32>(), 0..100)) {
            assert_eq!(reverse(&reverse(v)), *v);
        }

        // 屬性：反轉保持長度不變
        #[test]
        fn test_reverse_preserves_length(ref v in prop::collection::vec(any::<i32>(), 0..100)) {
            assert_eq!(reverse(v).len(), v.len());
        }

        // 屬性：非空白字元數 ≤ 原字串長度
        #[test]
        fn test_count_le_len(s in "\\PC*") {
            assert!(count_non_whitespace(&s) <= s.len());
        }

        // 屬性：飽和加法結果介於 i64::MIN 與 i64::MAX 之間
        #[test]
        fn test_saturating_add_bounded(a in any::<i64>(), b in any::<i64>()) {
            let result = saturating_add(a, b);
            assert!(result >= i64::MIN);
            assert!(result <= i64::MAX);
        }

        // 屬性：飽和加法交換律
        #[test]
        fn test_saturating_add_commutative(a in any::<i64>(), b in any::<i64>()) {
            assert_eq!(saturating_add(a, b), saturating_add(b, a));
        }

        // 屬性：空集合反轉還是空集合
        #[test]
        fn test_reverse_empty(_dummy in Just(())) {
            let empty: Vec<i32> = vec![];
            assert_eq!(reverse(&empty), empty);
        }
    }

    // 使用 prop_compose! 建立自訂策略
    prop_compose! {
        /// 產生 1..=100 的正整數對
        fn positive_pair()(a in 1i32..=100, b in 1i32..=100) -> (i32, i32) {
            (a, b)
        }
    }

    proptest! {
        #[test]
        fn test_positive_add(pair in positive_pair()) {
            let (a, b) = pair;
            // 兩個正整數相加必為正
            assert!(a + b > 0, "正整數相加結果應為正: {a} + {b}");
        }
    }
}

fn main() {
    println!("請用 cargo test 執行測試");
}
