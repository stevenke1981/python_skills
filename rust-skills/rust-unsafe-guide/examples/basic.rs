// basic.rs — raw pointer 操作 + safe wrapper
//
// 展示重點：
//   1. raw pointer 的建立與解引用
//   2. 安全封裝：對外提供安全 API，內部使用 unsafe
//   3. NonNull 取代裸 *mut T
//   4. SAFETY 註解規範

use std::ptr::NonNull;

// ============================================================
// 範例一：raw pointer 基本操作
// ============================================================

/// 透過 raw pointer 交換兩個值
///
/// # Safety
/// - `a` 和 `b` 必須是有效的、已對齊的、可寫入的指標
/// - `a` 和 `b` 不得指向重疊記憶體
unsafe fn swap_raw<T>(a: *mut T, b: *mut T) {
    // SAFETY: 呼叫端保證 a、b 有效且不重疊
    unsafe {
        let tmp = std::ptr::read(a);
        std::ptr::copy_nonoverlapping(b, a, 1);
        std::ptr::write(b, tmp);
    }
}

/// 安全封裝：接受可變引用，內部轉為 raw pointer
fn safe_swap<T>(a: &mut T, b: &mut T) {
    // SAFETY: &mut T 保證指標有效、對齊、可寫入；
    //         Rust 借用規則保證兩個 &mut 不重疊
    unsafe {
        swap_raw(a as *mut T, b as *mut T);
    }
}

// ============================================================
// 範例二：NonNull 安全包裝器
// ============================================================

/// 一個持有堆疊配置值的簡單 Box-like 結構
struct SimpleBox<T> {
    ptr: NonNull<T>,
}

impl<T> SimpleBox<T> {
    /// 在堆疊上配置一個值
    fn new(value: T) -> Self {
        let boxed = Box::new(value);
        let raw = Box::into_raw(boxed);
        // SAFETY: Box::into_raw 保證回傳非 null 指標
        let ptr = unsafe { NonNull::new_unchecked(raw) };
        SimpleBox { ptr }
    }

    /// 取得內部值的不可變引用
    fn as_ref(&self) -> &T {
        // SAFETY: ptr 在 new() 中從 Box 取得，保證有效且已對齊；
        //         &self 保證我們持有共享存取權
        unsafe { self.ptr.as_ref() }
    }

    /// 取得內部值的可變引用
    fn as_mut(&mut self) -> &mut T {
        // SAFETY: ptr 在 new() 中從 Box 取得，保證有效且已對齊；
        //         &mut self 保證我們持有獨佔存取權
        unsafe { self.ptr.as_mut() }
    }
}

impl<T> Drop for SimpleBox<T> {
    fn drop(&mut self) {
        // SAFETY: ptr 來自 Box::into_raw，尚未被釋放（只 drop 一次）
        unsafe {
            let _ = Box::from_raw(self.ptr.as_ptr());
        }
    }
}

// ============================================================
// 範例三：安全的切片分割
// ============================================================

/// 將切片在指定索引處分割為兩個不重疊的可變切片
fn split_at_mut<T>(slice: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    let len = slice.len();
    assert!(mid <= len, "索引 {mid} 超出切片長度 {len}");

    let ptr = slice.as_mut_ptr();

    // SAFETY:
    //   - ptr 來自有效切片，前 mid 個元素在範圍內
    //   - ptr.add(mid) 不超過 slice 的結尾（mid <= len）
    //   - 兩個切片不重疊（[0..mid] 和 [mid..len]）
    //   - 原始切片的 &mut 保證無其他別名
    unsafe {
        (
            std::slice::from_raw_parts_mut(ptr, mid),
            std::slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

// ============================================================
// 範例四：mutable static + 安全替代
// ============================================================

/// 不推薦：使用 static mut（容易產生 data race）
static mut COUNTER_UNSAFE: u64 = 0;

/// 推薦：使用 AtomicU64 取代 static mut
use std::sync::atomic::{AtomicU64, Ordering};
static COUNTER_SAFE: AtomicU64 = AtomicU64::new(0);

fn increment_safe() -> u64 {
    COUNTER_SAFE.fetch_add(1, Ordering::Relaxed)
}

// ============================================================
// 測試（可用 cargo +nightly miri test 驗證）
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_swap() {
        // 驗證安全交換函式
        let mut a = 10;
        let mut b = 20;
        safe_swap(&mut a, &mut b);
        assert_eq!(a, 20);
        assert_eq!(b, 10);
    }

    #[test]
    fn test_simple_box() {
        // 驗證 SimpleBox 的建立、讀取、修改
        let mut sb = SimpleBox::new(42);
        assert_eq!(*sb.as_ref(), 42);
        *sb.as_mut() = 99;
        assert_eq!(*sb.as_ref(), 99);
        // drop 時自動釋放記憶體
    }

    #[test]
    fn test_simple_box_string() {
        // 驗證 SimpleBox 處理含 heap 資料的型別
        let sb = SimpleBox::new(String::from("hello unsafe"));
        assert_eq!(sb.as_ref(), "hello unsafe");
    }

    #[test]
    fn test_split_at_mut() {
        // 驗證安全切片分割
        let mut data = vec![1, 2, 3, 4, 5];
        let (left, right) = split_at_mut(&mut data, 3);
        assert_eq!(left, &[1, 2, 3]);
        assert_eq!(right, &[4, 5]);

        // 可同時修改兩半
        left[0] = 10;
        right[0] = 40;
        drop(left);
        drop(right);
        assert_eq!(data, vec![10, 2, 3, 40, 5]);
    }

    #[test]
    fn test_split_at_mut_empty() {
        // 邊界情況：在 0 處分割
        let mut data = vec![1, 2, 3];
        let (left, right) = split_at_mut(&mut data, 0);
        assert!(left.is_empty());
        assert_eq!(right, &[1, 2, 3]);
    }

    #[test]
    fn test_atomic_counter() {
        // 驗證原子計數器
        let first = increment_safe();
        let second = increment_safe();
        assert_eq!(second, first + 1);
    }
}

fn main() {
    // 示範 raw pointer 交換
    let mut x = String::from("左");
    let mut y = String::from("右");
    println!("交換前: x={x}, y={y}");
    safe_swap(&mut x, &mut y);
    println!("交換後: x={x}, y={y}");

    // 示範 SimpleBox
    let sb = SimpleBox::new(vec![1, 2, 3]);
    println!("SimpleBox 內容: {:?}", sb.as_ref());

    // 示範切片分割
    let mut nums = vec![10, 20, 30, 40, 50];
    let (a, b) = split_at_mut(&mut nums, 2);
    println!("左半: {a:?}, 右半: {b:?}");

    // 示範安全計數器
    println!("計數器: {}", increment_safe());
    println!("計數器: {}", increment_safe());
}
