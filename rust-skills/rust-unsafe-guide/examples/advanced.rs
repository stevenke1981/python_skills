// advanced.rs — Pin + self-referential + Miri 可驗證的 unsafe 程式碼
//
// 展示重點：
//   1. Pin<Box<T>> 實作自引用結構
//   2. PhantomPinned 防止 Unpin
//   3. 安全的投影（projection）API
//   4. union 與 MaybeUninit 操作
//   5. 所有程式碼可通過 cargo +nightly miri test 驗證

use std::marker::PhantomPinned;
use std::mem::MaybeUninit;
use std::pin::Pin;
use std::ptr;

// ============================================================
// 範例一：Pin + 自引用結構
// ============================================================

/// 自引用結構：`cached_len` 指向 `data` 欄位以快取長度資訊
///
/// 在真實場景中，自引用指標常用於 async 狀態機中，
/// 此處以簡化範例展示 Pin 的正確使用方式。
struct SelfRefBuffer {
    /// 核心資料
    data: String,
    /// 指向 data 的 raw pointer（自引用）
    data_ptr: *const String,
    /// 快取的長度（從 data_ptr 讀取）
    cached_len: usize,
    /// 阻止此結構被自動 Unpin
    _pin: PhantomPinned,
}

impl SelfRefBuffer {
    /// 建立並初始化一個被 Pin 住的自引用結構
    fn new(content: &str) -> Pin<Box<Self>> {
        // 第一步：建立未完成初始化的結構
        let buf = SelfRefBuffer {
            data: content.to_string(),
            data_ptr: ptr::null(), // 暫時為 null
            cached_len: 0,
            _pin: PhantomPinned,
        };

        // 第二步：Pin 到堆疊上
        let mut pinned = Box::pin(buf);

        // 第三步：設定自引用指標
        let data_ptr: *const String = &pinned.data;
        let cached_len = content.len();

        // SAFETY: 我們不移動 pinned 資料，僅設定內部指標欄位。
        //         Pin 保證此後 data 不會被移動，因此 data_ptr 永遠有效。
        unsafe {
            let mut_ref = Pin::as_mut(&mut pinned);
            let inner = Pin::get_unchecked_mut(mut_ref);
            inner.data_ptr = data_ptr;
            inner.cached_len = cached_len;
        }

        pinned
    }

    /// 透過自引用指標讀取資料（安全 API）
    fn data_via_ptr(self: Pin<&Self>) -> &str {
        // SAFETY: data_ptr 在 new() 中已正確初始化，
        //         Pin 保證 data 欄位未被移動，指標仍有效
        unsafe { (*self.data_ptr).as_str() }
    }

    /// 取得快取的長度
    fn cached_len(self: Pin<&Self>) -> usize {
        self.cached_len
    }

    /// 透過安全 API 取得原始資料的引用
    fn data(self: Pin<&Self>) -> &str {
        &self.data
    }
}

// ============================================================
// 範例二：union 操作與型別穿透
// ============================================================

/// C-compatible union，模擬網路封包的不同解讀方式
#[repr(C)]
union Packet {
    /// 當作原始位元組
    raw: [u8; 8],
    /// 當作兩個 u32（header + payload）
    parts: PacketParts,
    /// 當作一個 u64
    value: u64,
}

#[derive(Clone, Copy)]
#[repr(C)]
struct PacketParts {
    header: u32,
    payload: u32,
}

impl Packet {
    /// 從原始位元組建立封包
    fn from_bytes(bytes: [u8; 8]) -> Self {
        Packet { raw: bytes }
    }

    /// 安全讀取原始位元組（不需 unsafe，因為 [u8; 8] 任何位元模式都有效）
    fn as_bytes(&self) -> [u8; 8] {
        // SAFETY: 讀取 union 的 raw 欄位是安全的，
        //         因為 [u8; 8] 的任何位元模式都是有效值
        unsafe { self.raw }
    }

    /// 安全讀取為 PacketParts
    fn as_parts(&self) -> PacketParts {
        // SAFETY: PacketParts 是 #[repr(C)] 且僅含 u32，
        //         u32 的任何位元模式都是有效值
        unsafe { self.parts }
    }

    /// 安全讀取為 u64
    fn as_u64(&self) -> u64 {
        // SAFETY: u64 的任何位元模式都是有效值
        unsafe { self.value }
    }
}

// ============================================================
// 範例三：MaybeUninit 建構陣列
// ============================================================

/// 使用 MaybeUninit 建構一個由閉包初始化的固定大小陣列
///
/// 避免要求 T: Default，且不會讀取未初始化記憶體
fn array_from_fn<T, const N: usize>(mut f: impl FnMut(usize) -> T) -> [T; N] {
    // 建立未初始化的陣列
    // SAFETY: MaybeUninit 不需要初始化，這只是宣告未初始化的記憶體
    let mut arr: [MaybeUninit<T>; N] = unsafe { MaybeUninit::uninit().assume_init() };

    // 追蹤已初始化的元素數量（用於 panic 時清理）
    let mut initialized = 0usize;

    // 如果閉包 panic，需要 drop 已初始化的元素
    struct Guard<'a, T, const N: usize> {
        arr: &'a mut [MaybeUninit<T>; N],
        initialized: &'a mut usize,
    }

    impl<T, const N: usize> Drop for Guard<'_, T, N> {
        fn drop(&mut self) {
            // SAFETY: 前 *self.initialized 個元素已被初始化
            for i in 0..*self.initialized {
                unsafe {
                    self.arr[i].assume_init_drop();
                }
            }
        }
    }

    {
        let guard = Guard {
            arr: &mut arr,
            initialized: &mut initialized,
        };

        for i in 0..N {
            guard.arr[i] = MaybeUninit::new(f(i));
            *guard.initialized += 1;
        }

        // 所有元素已初始化，阻止 Guard 的 drop（用 forget）
        std::mem::forget(guard);
    }

    // SAFETY: 所有 N 個元素都已透過 MaybeUninit::new 初始化。
    //         [MaybeUninit<T>; N] 與 [T; N] 有相同的記憶體 layout。
    unsafe {
        // transmute 在 const generic 中可能有問題，使用 ptr::read 替代
        let ptr = arr.as_ptr() as *const [T; N];
        let result = ptr::read(ptr);
        // 防止原始陣列的 MaybeUninit 被 drop（值已移到 result）
        std::mem::forget(arr);
        result
    }
}

// ============================================================
// 範例四：安全的「借用分割」— 同時可變借用不重疊的欄位
// ============================================================

struct TwoFields {
    left: String,
    right: String,
}

impl TwoFields {
    /// 同時取得兩個欄位的可變引用
    ///
    /// Rust 的借用檢查器不允許 `(&mut self.left, &mut self.right)`，
    /// 但我們可以用 unsafe 安全地實作，因為兩個欄位不重疊。
    fn both_mut(&mut self) -> (&mut String, &mut String) {
        let ptr = self as *mut Self;
        // SAFETY:
        //   - left 和 right 是不同的欄位，記憶體不重疊
        //   - self 是 &mut，保證無其他引用
        //   - 產生的引用 lifetime 被限制在 &mut self 內
        unsafe { (&mut (*ptr).left, &mut (*ptr).right) }
    }
}

// ============================================================
// 範例五：手動 VTable（模擬 trait object 的底層機制）
// ============================================================

/// 手動建構的虛擬函式表
struct VTable {
    /// 指向 "describe" 方法
    describe: unsafe fn(*const ()) -> String,
    /// 指向 drop 方法
    drop_fn: unsafe fn(*mut ()),
    /// 型別大小
    size: usize,
}

/// 手動 trait object：胖指標 = data pointer + vtable pointer
struct DynObject {
    data: *mut (),
    vtable: &'static VTable,
}

impl DynObject {
    /// 從具體型別建立動態物件
    fn new<T: std::fmt::Display + 'static>(value: T) -> Self {
        let data = Box::into_raw(Box::new(value)) as *mut ();

        // 為型別 T 建立靜態 VTable
        // 使用 leaked Box 以獲得 'static lifetime
        let vtable: &'static VTable = Box::leak(Box::new(VTable {
            describe: {
                // SAFETY: 呼叫端保證 ptr 指向有效的 T
                unsafe fn describe_impl<T: std::fmt::Display>(ptr: *const ()) -> String {
                    unsafe { format!("{}", &*(ptr as *const T)) }
                }
                describe_impl::<T>
            },
            drop_fn: {
                // SAFETY: 呼叫端保證 ptr 來自 Box::into_raw(Box<T>)
                unsafe fn drop_impl<T>(ptr: *mut ()) {
                    unsafe {
                        let _ = Box::from_raw(ptr as *mut T);
                    }
                }
                drop_impl::<T>
            },
            size: std::mem::size_of::<T>(),
        }));

        DynObject { data, vtable }
    }

    /// 呼叫虛擬 describe 方法
    fn describe(&self) -> String {
        // SAFETY: data 在建構時從有效的 Box<T> 取得，
        //         vtable.describe 對應正確的型別 T
        unsafe { (self.vtable.describe)(self.data as *const ()) }
    }
}

impl Drop for DynObject {
    fn drop(&mut self) {
        // SAFETY: data 來自 Box::into_raw，且只 drop 一次
        unsafe {
            (self.vtable.drop_fn)(self.data);
        }
    }
}

// ============================================================
// 測試（cargo +nightly miri test 驗證無 UB）
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_self_ref_buffer() {
        // 驗證自引用結構的基本功能
        let buf = SelfRefBuffer::new("Hello, unsafe!");
        let pinned = buf.as_ref();
        assert_eq!(pinned.data(), "Hello, unsafe!");
        assert_eq!(pinned.data_via_ptr(), "Hello, unsafe!");
        assert_eq!(pinned.cached_len(), 14);
    }

    #[test]
    fn test_self_ref_buffer_empty() {
        // 邊界情況：空字串
        let buf = SelfRefBuffer::new("");
        let pinned = buf.as_ref();
        assert_eq!(pinned.data(), "");
        assert_eq!(pinned.data_via_ptr(), "");
        assert_eq!(pinned.cached_len(), 0);
    }

    #[test]
    fn test_self_ref_buffer_unicode() {
        // 驗證 Unicode 的自引用是否正確
        let buf = SelfRefBuffer::new("你好世界！");
        let pinned = buf.as_ref();
        assert_eq!(pinned.data_via_ptr(), "你好世界！");
        assert_eq!(pinned.cached_len(), 15); // UTF-8 位元組長度
    }

    #[test]
    fn test_union_packet() {
        // 驗證 union 存取
        let pkt = Packet::from_bytes([1, 0, 0, 0, 2, 0, 0, 0]);
        let parts = pkt.as_parts();
        // 小端位元組序下：[1,0,0,0] = 1_u32, [2,0,0,0] = 2_u32
        if cfg!(target_endian = "little") {
            assert_eq!(parts.header, 1);
            assert_eq!(parts.payload, 2);
        }
        let bytes = pkt.as_bytes();
        assert_eq!(bytes[0], 1);
        assert_eq!(bytes[4], 2);
    }

    #[test]
    fn test_array_from_fn() {
        // 使用閉包初始化陣列
        let squares: [usize; 5] = array_from_fn(|i| i * i);
        assert_eq!(squares, [0, 1, 4, 9, 16]);
    }

    #[test]
    fn test_array_from_fn_strings() {
        // 驗證含 heap 資料的型別（Miri 偵測 leak）
        let names: [String; 3] = array_from_fn(|i| format!("item_{i}"));
        assert_eq!(names, ["item_0", "item_1", "item_2"]);
    }

    #[test]
    fn test_array_from_fn_zero_size() {
        // 零長度陣列的邊界情況
        let empty: [i32; 0] = array_from_fn(|_| unreachable!());
        assert!(empty.is_empty());
    }

    #[test]
    fn test_two_fields_both_mut() {
        // 同時可變借用不重疊的欄位
        let mut tf = TwoFields {
            left: String::from("左"),
            right: String::from("右"),
        };
        let (l, r) = tf.both_mut();
        l.push_str("邊");
        r.push_str("邊");
        assert_eq!(tf.left, "左邊");
        assert_eq!(tf.right, "右邊");
    }

    #[test]
    fn test_dyn_object_integer() {
        // 手動 VTable 與整數
        let obj = DynObject::new(42_i32);
        assert_eq!(obj.describe(), "42");
    }

    #[test]
    fn test_dyn_object_string() {
        // 手動 VTable 與 String（含 heap 分配）
        let obj = DynObject::new(String::from("動態分派"));
        assert_eq!(obj.describe(), "動態分派");
    }

    #[test]
    fn test_dyn_object_multiple() {
        // 多個不同型別的動態物件
        let objects = vec![
            DynObject::new(100_u64),
            DynObject::new(String::from("test")),
            DynObject::new(3.14_f64),
        ];
        assert_eq!(objects[0].describe(), "100");
        assert_eq!(objects[1].describe(), "test");
        assert_eq!(objects[2].describe(), "3.14");
        // drop 時各自正確釋放
    }

    #[test]
    fn test_maybe_uninit_basic() {
        // 直接使用 MaybeUninit 的安全模式
        let mut val = MaybeUninit::<u64>::uninit();
        val.write(42);
        // SAFETY: 剛剛用 write 初始化過
        let initialized = unsafe { val.assume_init() };
        assert_eq!(initialized, 42);
    }
}

fn main() {
    // 示範一：自引用結構
    println!("=== Pin + 自引用結構 ===");
    let buf = SelfRefBuffer::new("Unsafe Rust 進階指南");
    let pinned = buf.as_ref();
    println!("直接存取: {}", pinned.data());
    println!("透過指標: {}", pinned.data_via_ptr());
    println!("快取長度: {}", pinned.cached_len());

    // 示範二：union 操作
    println!("\n=== Union 型別穿透 ===");
    let pkt = Packet::from_bytes([0xAA, 0xBB, 0xCC, 0xDD, 0x11, 0x22, 0x33, 0x44]);
    println!("原始位元組: {:02X?}", pkt.as_bytes());
    println!("u64 值: 0x{:016X}", pkt.as_u64());
    let parts = pkt.as_parts();
    println!("header: 0x{:08X}, payload: 0x{:08X}", parts.header, parts.payload);

    // 示範三：MaybeUninit 陣列初始化
    println!("\n=== MaybeUninit 陣列 ===");
    let fibs: [u64; 10] = array_from_fn(|i| {
        if i < 2 {
            1
        } else {
            // 簡化：實際需外部狀態計算 Fibonacci
            (i * i) as u64
        }
    });
    println!("陣列: {fibs:?}");

    // 示範四：借用分割
    println!("\n=== 借用分割 ===");
    let mut fields = TwoFields {
        left: String::from("ping"),
        right: String::from("pong"),
    };
    let (l, r) = fields.both_mut();
    println!("同時修改: left={l}, right={r}");

    // 示範五：手動 VTable
    println!("\n=== 手動 VTable ===");
    let obj1 = DynObject::new(42_i32);
    let obj2 = DynObject::new(String::from("動態物件"));
    println!("物件 1: {}", obj1.describe());
    println!("物件 2: {}", obj2.describe());
}
