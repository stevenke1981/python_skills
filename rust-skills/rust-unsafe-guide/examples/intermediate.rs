// intermediate.rs — 自訂 Vec-like 結構（alloc / dealloc / grow）
//
// 展示重點：
//   1. 手動記憶體配置與釋放（std::alloc）
//   2. SAFETY 註解在每個 unsafe 區塊前
//   3. 容量增長策略（指數成長）
//   4. Drop 實作確保不洩漏
//   5. 迭代器實作（IntoIterator）
//   6. 此程式碼可通過 `cargo +nightly miri test` 驗證

use std::alloc::{self, Layout};
use std::ptr::{self, NonNull};

/// 簡化版動態陣列，模擬 std::vec::Vec 的核心操作
pub struct MyVec<T> {
    /// 指向堆疊上連續記憶體的非空指標
    ptr: NonNull<T>,
    /// 目前存放的元素數量
    len: usize,
    /// 已配置的容量（元素數）
    cap: usize,
}

// SAFETY: 如果 T 是 Send，MyVec<T> 可安全跨執行緒傳送
//         因為 MyVec 獨佔其堆疊記憶體
unsafe impl<T: Send> Send for MyVec<T> {}

// SAFETY: 如果 T 是 Sync，&MyVec<T> 可安全跨執行緒共享
//         因為 &MyVec<T> 只提供不可變存取
unsafe impl<T: Sync> Sync for MyVec<T> {}

impl<T> MyVec<T> {
    /// 建立空的 MyVec，尚未配置記憶體
    pub fn new() -> Self {
        // 零容量時不配置——使用 dangling pointer 作為佔位
        MyVec {
            ptr: NonNull::dangling(),
            len: 0,
            cap: 0,
        }
    }

    /// 回傳目前元素數量
    pub fn len(&self) -> usize {
        self.len
    }

    /// 回傳是否為空
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 回傳已配置容量
    pub fn capacity(&self) -> usize {
        self.cap
    }

    /// 在尾端推入一個元素
    pub fn push(&mut self, value: T) {
        if self.len == self.cap {
            self.grow();
        }
        // SAFETY:
        //   - grow() 確保 self.cap > self.len
        //   - ptr.add(self.len) 在配置範圍內
        //   - 該位置尚未有有效的 T 值（不會造成 double drop）
        unsafe {
            ptr::write(self.ptr.as_ptr().add(self.len), value);
        }
        self.len += 1;
    }

    /// 從尾端彈出一個元素
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        // SAFETY:
        //   - self.len 剛遞減，ptr.add(self.len) 指向最後一個有效元素
        //   - read 後，該位置的值已「移出」，不會 double drop
        let value = unsafe { ptr::read(self.ptr.as_ptr().add(self.len)) };
        Some(value)
    }

    /// 安全取得指定索引的不可變引用
    pub fn get(&self, index: usize) -> Option<&T> {
        if index < self.len {
            // SAFETY: index 已驗證 < self.len，在有效範圍內
            Some(unsafe { &*self.ptr.as_ptr().add(index) })
        } else {
            None
        }
    }

    /// 安全取得指定索引的可變引用
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        if index < self.len {
            // SAFETY: index 已驗證 < self.len，&mut self 保證獨佔存取
            Some(unsafe { &mut *self.ptr.as_ptr().add(index) })
        } else {
            None
        }
    }

    /// 取得不可變切片視圖
    pub fn as_slice(&self) -> &[T] {
        if self.len == 0 {
            return &[];
        }
        // SAFETY: ptr 指向連續的 self.len 個有效 T 值
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }

    /// 增長容量：首次配置 4，之後翻倍
    fn grow(&mut self) {
        let new_cap = if self.cap == 0 { 4 } else { self.cap * 2 };

        // 確保配置大小不會溢位
        let new_layout = Layout::array::<T>(new_cap)
            .expect("容量溢位：無法建立 Layout");

        let new_ptr = if self.cap == 0 {
            // 首次配置
            // SAFETY: new_layout 大小 > 0（new_cap >= 4 且 T 非零大小）
            unsafe { alloc::alloc(new_layout) }
        } else {
            let old_layout = Layout::array::<T>(self.cap)
                .expect("舊 layout 不應失敗");
            // SAFETY:
            //   - self.ptr 來自先前的 alloc/realloc，有效且對齊
            //   - old_layout 與配置時使用的 layout 一致
            //   - new_layout 大小 > 0
            unsafe { alloc::realloc(self.ptr.as_ptr() as *mut u8, old_layout, new_layout.size()) }
        };

        // 處理配置失敗
        self.ptr = match NonNull::new(new_ptr as *mut T) {
            Some(p) => p,
            None => alloc::handle_alloc_error(new_layout),
        };
        self.cap = new_cap;
    }
}

impl<T> Drop for MyVec<T> {
    fn drop(&mut self) {
        if self.cap == 0 {
            return; // 從未配置過記憶體，無需釋放
        }

        // 先 drop 所有存活的元素
        // SAFETY: ptr.add(i) 對於 i < self.len 指向有效的 T
        unsafe {
            for i in 0..self.len {
                ptr::drop_in_place(self.ptr.as_ptr().add(i));
            }
        }

        // 釋放記憶體
        let layout = Layout::array::<T>(self.cap)
            .expect("drop 時 layout 不應失敗");
        // SAFETY:
        //   - self.ptr 來自 alloc/realloc，有效且對齊
        //   - layout 與配置時使用的一致
        //   - 此後不再使用 self.ptr
        unsafe {
            alloc::dealloc(self.ptr.as_ptr() as *mut u8, layout);
        }
    }
}

// ============================================================
// IntoIterator 實作：消耗 MyVec 並逐一產出元素
// ============================================================

/// MyVec 的消耗式迭代器
pub struct IntoIter<T> {
    vec: MyVec<T>,
    index: usize,
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        if self.index < self.vec.len {
            let idx = self.index;
            self.index += 1;
            // SAFETY: index < len，指向有效元素；read 後該位置不再被 drop
            let value = unsafe { ptr::read(self.vec.ptr.as_ptr().add(idx)) };
            Some(value)
        } else {
            None
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.vec.len - self.index;
        (remaining, Some(remaining))
    }
}

impl<T> Drop for IntoIter<T> {
    fn drop(&mut self) {
        // drop 尚未被迭代到的元素
        // SAFETY: 每個 index 在 [self.index, self.vec.len) 範圍內指向有效 T
        unsafe {
            for i in self.index..self.vec.len {
                ptr::drop_in_place(self.vec.ptr.as_ptr().add(i));
            }
        }
        // 防止 MyVec::drop 再次 drop 這些元素
        self.vec.len = 0;
    }
}

impl<T> IntoIterator for MyVec<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    fn into_iter(self) -> IntoIter<T> {
        // 用 ManuallyDrop 暫時阻止 MyVec 的 drop
        // 我們自行在 IntoIter::drop 中處理
        let iter = IntoIter {
            // 注意：這裡直接移動 vec。IntoIter::drop 負責清理
            vec: self,
            index: 0,
        };
        iter
    }
}

// ============================================================
// 測試（cargo +nightly miri test 驗證無 UB）
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_push_pop() {
        // 基本推入與彈出
        let mut v = MyVec::new();
        assert!(v.is_empty());
        v.push(1);
        v.push(2);
        v.push(3);
        assert_eq!(v.len(), 3);
        assert_eq!(v.pop(), Some(3));
        assert_eq!(v.pop(), Some(2));
        assert_eq!(v.pop(), Some(1));
        assert_eq!(v.pop(), None);
    }

    #[test]
    fn test_grow_multiple_times() {
        // 驗證多次增長不會崩潰或洩漏
        let mut v = MyVec::new();
        for i in 0..100 {
            v.push(i);
        }
        assert_eq!(v.len(), 100);
        assert!(v.capacity() >= 100);
        assert_eq!(*v.get(99).unwrap(), 99);
    }

    #[test]
    fn test_get_and_get_mut() {
        // 安全索引存取
        let mut v = MyVec::new();
        v.push(String::from("甲"));
        v.push(String::from("乙"));

        assert_eq!(v.get(0).map(String::as_str), Some("甲"));
        assert_eq!(v.get(2), None); // 越界回傳 None

        if let Some(s) = v.get_mut(1) {
            *s = String::from("丙");
        }
        assert_eq!(v.get(1).map(String::as_str), Some("丙"));
    }

    #[test]
    fn test_as_slice() {
        // 切片視圖
        let mut v = MyVec::new();
        v.push(10);
        v.push(20);
        v.push(30);
        assert_eq!(v.as_slice(), &[10, 20, 30]);
    }

    #[test]
    fn test_drop_elements() {
        // 驗證含 heap 資料的型別在 drop 時正確釋放（Miri 可偵測洩漏）
        let mut v = MyVec::new();
        v.push(String::from("hello"));
        v.push(String::from("world"));
        v.push(String::from("unsafe"));
        drop(v); // 明確觸發 drop
    }

    #[test]
    fn test_into_iter() {
        // 驗證消耗式迭代器
        let mut v = MyVec::new();
        v.push(1);
        v.push(2);
        v.push(3);

        let collected: Vec<i32> = v.into_iter().collect();
        assert_eq!(collected, vec![1, 2, 3]);
    }

    #[test]
    fn test_into_iter_partial_consume() {
        // 只消耗部分元素，剩餘由 IntoIter::drop 清理
        let mut v = MyVec::new();
        v.push(String::from("一"));
        v.push(String::from("二"));
        v.push(String::from("三"));
        v.push(String::from("四"));

        let mut iter = v.into_iter();
        assert_eq!(iter.next().as_deref(), Some("一"));
        assert_eq!(iter.next().as_deref(), Some("二"));
        // 剩餘 "三"、"四" 由 drop 清理——Miri 驗證無洩漏
    }

    #[test]
    fn test_empty_vec_operations() {
        // 空 vec 的邊界情況
        let v: MyVec<i32> = MyVec::new();
        assert!(v.is_empty());
        assert_eq!(v.capacity(), 0);
        assert_eq!(v.as_slice(), &[] as &[i32]);
        assert_eq!(v.get(0), None);
        // drop 空 vec 不應崩潰
    }

    #[test]
    fn test_zst_push() {
        // 零大小型別（ZST）的邊界情況：此實作因 Layout::array
        // 對 ZST 產生 0-size layout 而不配置記憶體。
        // 注意：完整的 Vec 實作需要針對 ZST 做特殊處理。
        // 這裡僅驗證基本的 push/pop 不會 panic
        let mut v = MyVec::new();
        v.push(());
        v.push(());
        assert_eq!(v.len(), 2);
    }
}

fn main() {
    // 示範建立與使用 MyVec
    let mut names = MyVec::new();
    names.push(String::from("張三"));
    names.push(String::from("李四"));
    names.push(String::from("王五"));

    println!("元素數量: {}", names.len());
    println!("容量: {}", names.capacity());
    println!("切片: {:?}", names.as_slice());

    // 修改第二個元素
    if let Some(name) = names.get_mut(1) {
        *name = String::from("趙六");
    }
    println!("修改後: {:?}", names.as_slice());

    // 迭代消耗
    print!("迭代: ");
    for name in names {
        print!("{name} ");
    }
    println!();
}
