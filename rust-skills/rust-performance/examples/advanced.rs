// advanced.rs — Flamegraph 流程 / DHAT 記憶體分析 / Arena Allocator / SIMD 友善佈局
//
// 本檔案展示進階效能優化技術。部分功能需要特定 crate 依賴。
// 編譯：cargo run --release --example advanced

// ============================================================
// 範例 1：DHAT 堆記憶體分析
// ============================================================
// Cargo.toml:
//   [dependencies]
//   dhat = { version = "0.3", optional = true }
//
//   [features]
//   dhat-heap = ["dhat"]
//
// 執行：cargo run --release --features dhat-heap

#[cfg(feature = "dhat-heap")]
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

/// 設定 DHAT profiler 並執行目標程式碼
fn demo_dhat_profiling() {
    #[cfg(feature = "dhat-heap")]
    let _profiler = dhat::Profiler::new_heap();

    // 故意觸發大量堆配置以觀察 DHAT 輸出
    let mut collections: Vec<Vec<u64>> = Vec::new();
    for i in 0..100 {
        // 每次建立不同大小的 Vec — 模擬真實場景的不同配置模式
        let v: Vec<u64> = (0..i * 100).map(|x| x * x).collect();
        collections.push(v);
    }

    // DHAT 會在程式結束時輸出 dhat-heap.json
    // 使用 Firefox 的 DHAT Viewer 開啟：
    //   https://nnethercote.github.io/dh_view/dh_view.html
    println!("DHAT: 建立了 {} 個集合", collections.len());
}

// ============================================================
// 範例 2：Arena Allocator（bumpalo）
// ============================================================
// Cargo.toml:
//   [dependencies]
//   bumpalo = { version = "3.16", features = ["collections"] }

/// 模擬 AST 節點 — 典型的 arena allocator 使用場景
#[derive(Debug)]
enum Expr<'a> {
    Num(f64),
    Add(&'a Expr<'a>, &'a Expr<'a>),
    Mul(&'a Expr<'a>, &'a Expr<'a>),
}

/// 使用標準配置建立 AST — 每個節點獨立配置在堆上
fn build_ast_boxed(depth: u32) -> Box<Expr<'static>> {
    if depth == 0 {
        Box::new(Expr::Num(1.0))
    } else {
        let left = Box::leak(build_ast_boxed(depth - 1));
        let right = Box::leak(build_ast_boxed(depth - 1));
        Box::new(Expr::Add(left, right))
    }
}

/// 使用 arena 建立 AST — 所有節點配置在同一區塊
/// 優勢：配置極快（bump pointer）、一次性釋放、cache 友善
fn build_ast_arena<'a>(arena: &'a bumpalo::Bump, depth: u32) -> &'a Expr<'a> {
    if depth == 0 {
        arena.alloc(Expr::Num(1.0))
    } else {
        let left = build_ast_arena(arena, depth - 1);
        let right = build_ast_arena(arena, depth - 1);
        arena.alloc(Expr::Add(left, right))
    }
}

/// 使用 bumpalo::collections::Vec 在 arena 中配置 Vec
fn demo_arena_collections() {
    use bumpalo::Bump;
    use bumpalo::collections::Vec as BumpVec;

    let arena = Bump::new();

    // 在 arena 中建立字串
    let greeting = arena.alloc_str("hello from arena");

    // 在 arena 中建立 Vec
    let mut numbers = BumpVec::new_in(&arena);
    for i in 0..1000 {
        numbers.push(i as u64);
    }

    // 所有配置的總記憶體 — 一次性位於連續區塊中
    println!("Arena 字串: {greeting}");
    println!("Arena Vec 長度: {}", numbers.len());
    println!("Arena 已配置: {} bytes", arena.allocated_bytes());

    // arena 離開作用域時，所有記憶體一次性釋放 — 無需逐一 drop
}

// ============================================================
// 範例 3：SIMD 友善的 SoA 資料佈局
// ============================================================

/// AoS（Array of Structs）— 傳統佈局，每個粒子的欄位交錯儲存
/// 記憶體佈局：[x0,y0,z0,vx0,vy0,vz0, x1,y1,z1,vx1,vy1,vz1, ...]
/// SIMD 不友善：處理所有 x 座標需要跳躍式存取
#[derive(Clone)]
struct ParticleAoS {
    x: f32, y: f32, z: f32,
    vx: f32, vy: f32, vz: f32,
}

/// SoA（Struct of Arrays）— SIMD 友善佈局，同類欄位連續儲存
/// 記憶體佈局：[x0,x1,x2,...] [y0,y1,y2,...] [vx0,vx1,vx2,...]
/// SIMD 友善：連續載入 4/8 個 x 座標，一次運算
struct ParticlesSoA {
    x:  Vec<f32>,
    y:  Vec<f32>,
    z:  Vec<f32>,
    vx: Vec<f32>,
    vy: Vec<f32>,
    vz: Vec<f32>,
}

/// AoS 方式更新粒子位置 — 編譯器難以自動向量化
fn update_particles_aos(particles: &mut [ParticleAoS], dt: f32) {
    for p in particles.iter_mut() {
        p.x += p.vx * dt;
        p.y += p.vy * dt;
        p.z += p.vz * dt;
    }
}

/// SoA 方式更新粒子位置 — 編譯器可輕鬆自動向量化
/// 每個迴圈操作連續記憶體，SIMD 指令可一次處理 4-8 個元素
fn update_particles_soa(particles: &mut ParticlesSoA, dt: f32) {
    let n = particles.x.len();

    // 分開處理每個軸 — 每個迴圈操作連續的 f32 陣列
    for i in 0..n {
        particles.x[i] += particles.vx[i] * dt;
    }
    for i in 0..n {
        particles.y[i] += particles.vy[i] * dt;
    }
    for i in 0..n {
        particles.z[i] += particles.vz[i] * dt;
    }
}

/// 使用 iterator chain 的 SoA 更新（更慣用的寫法）
fn update_particles_soa_iter(particles: &mut ParticlesSoA, dt: f32) {
    particles.x.iter_mut().zip(particles.vx.iter())
        .for_each(|(x, vx)| *x += vx * dt);
    particles.y.iter_mut().zip(particles.vy.iter())
        .for_each(|(y, vy)| *y += vy * dt);
    particles.z.iter_mut().zip(particles.vz.iter())
        .for_each(|(z, vz)| *z += vz * dt);
}

impl ParticlesSoA {
    /// 建立指定數量的粒子（SoA 佈局）
    fn new(n: usize) -> Self {
        Self {
            x:  vec![0.0; n],
            y:  vec![0.0; n],
            z:  vec![0.0; n],
            vx: (0..n).map(|i| (i as f32) * 0.01).collect(),
            vy: (0..n).map(|i| (i as f32) * 0.02).collect(),
            vz: (0..n).map(|i| (i as f32) * 0.03).collect(),
        }
    }
}

// ============================================================
// 範例 4：Enum Dispatch 取代 Box<dyn Trait>
// ============================================================

/// 使用 trait object — 有動態分派與堆配置開銷
trait Shape {
    fn area(&self) -> f64;
}

struct Circle { radius: f64 }
struct Rect { w: f64, h: f64 }

impl Shape for Circle {
    fn area(&self) -> f64 { std::f64::consts::PI * self.radius * self.radius }
}
impl Shape for Rect {
    fn area(&self) -> f64 { self.w * self.h }
}

/// 動態分派版本 — 每次呼叫經過 vtable
fn total_area_dynamic(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

/// Enum dispatch 版本 — 靜態分派，無堆配置，可內聯
enum ShapeEnum {
    Circle { radius: f64 },
    Rect { w: f64, h: f64 },
}

impl ShapeEnum {
    fn area(&self) -> f64 {
        match self {
            ShapeEnum::Circle { radius } => {
                std::f64::consts::PI * radius * radius
            }
            ShapeEnum::Rect { w, h } => w * h,
        }
    }
}

/// 靜態分派版本 — 編譯器可內聯所有分支
fn total_area_enum(shapes: &[ShapeEnum]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

// ============================================================
// 範例 5：Flamegraph 使用流程（說明性程式碼）
// ============================================================

/// 模擬 CPU 密集工作 — flamegraph 會顯示此函式佔據大量時間
fn cpu_intensive_work(data: &mut [f64]) {
    // 故意做大量運算以產生明顯的 flamegraph 峰值
    for _ in 0..100 {
        for i in 1..data.len() {
            data[i] = (data[i] + data[i - 1]).sin();
        }
    }
}

/// Flamegraph 產生流程：
/// 1. 確保 release + debug info：
///    [profile.bench]
///    inherits = "release"
///    debug = true
///
/// 2. 執行命令：
///    cargo flamegraph --bin my_app     # 產生 flamegraph.svg
///    cargo flamegraph --bench my_bench # 對 benchmark 產生
///
/// 3. 開啟 flamegraph.svg 檢視熱點
///
/// 4. 常用選項：
///    --flamechart              # 時序圖模式（非合併）
///    --freq 997                # 取樣頻率
///    -- --bench filter_name    # 只跑特定 benchmark

fn main() {
    println!("=== DHAT 堆記憶體分析 ===");
    demo_dhat_profiling();

    println!("\n=== Arena Allocator ===");
    demo_arena_collections();

    // Arena AST 範例
    let arena = bumpalo::Bump::new();
    let _ast = build_ast_arena(&arena, 5);
    println!("Arena AST 配置: {} bytes", arena.allocated_bytes());

    println!("\n=== SoA vs AoS 粒子系統 ===");
    let n = 100_000;
    let dt = 0.016_f32; // 約 60 FPS 的時間步

    // AoS 版本
    let mut aos: Vec<ParticleAoS> = (0..n).map(|i| ParticleAoS {
        x: 0.0, y: 0.0, z: 0.0,
        vx: (i as f32) * 0.01,
        vy: (i as f32) * 0.02,
        vz: (i as f32) * 0.03,
    }).collect();
    update_particles_aos(&mut aos, dt);
    println!("AoS 第一個粒子位置: ({}, {}, {})", aos[0].x, aos[0].y, aos[0].z);

    // SoA 版本
    let mut soa = ParticlesSoA::new(n);
    update_particles_soa(&mut soa, dt);
    println!("SoA 第一個粒子位置: ({}, {}, {})", soa.x[0], soa.y[0], soa.z[0]);

    // SoA iterator 版本
    let mut soa2 = ParticlesSoA::new(n);
    update_particles_soa_iter(&mut soa2, dt);

    println!("\n=== Enum Dispatch vs Dynamic Dispatch ===");
    let enum_shapes = vec![
        ShapeEnum::Circle { radius: 5.0 },
        ShapeEnum::Rect { w: 3.0, h: 4.0 },
    ];
    println!("Enum dispatch 面積總和: {}", total_area_enum(&enum_shapes));

    let dyn_shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 5.0 }),
        Box::new(Rect { w: 3.0, h: 4.0 }),
    ];
    println!("Dynamic dispatch 面積總和: {}", total_area_dynamic(&dyn_shapes));

    println!("\n=== Flamegraph 示範（CPU 密集工作）===");
    let mut data = vec![1.0_f64; 10_000];
    cpu_intensive_work(&mut data);
    println!("CPU 密集工作完成，data[0] = {}", data[0]);

    // 提示使用者如何產生 flamegraph
    println!("\n=== 如何產生 Flamegraph ===");
    println!("1. cargo install flamegraph");
    println!("2. cargo flamegraph --release --bin advanced");
    println!("3. 開啟 flamegraph.svg 檢視熱點");
}
