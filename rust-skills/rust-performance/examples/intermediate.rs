// intermediate.rs — Criterion 微基準測試設定與 HashMap hasher 比較
//
// 此檔案展示如何使用 criterion 0.5 進行效能基準測試
// 實際執行需在 Cargo 專案中設定 [[bench]] 區段
//
// Cargo.toml 設定：
// [dev-dependencies]
// criterion = { version = "0.5", features = ["html_reports"] }
//
// [[bench]]
// name = "my_benchmark"
// harness = false
//
// 執行：cargo bench

use criterion::{
    black_box, criterion_group, criterion_main,
    BenchmarkId, Criterion, Throughput,
};
use std::collections::HashMap;

// ============================================================
// 被測函式：不同方式計算向量元素總和
// ============================================================

/// Iterator chain 方式
fn sum_iterator(data: &[u64]) -> u64 {
    data.iter().sum()
}

/// 手動迴圈方式
fn sum_manual_loop(data: &[u64]) -> u64 {
    let mut total: u64 = 0;
    for &x in data {
        total += x;
    }
    total
}

/// chunks 方式（模擬手動展開迴圈以助向量化）
fn sum_chunks(data: &[u64]) -> u64 {
    let mut total: u64 = 0;
    // 4 個一組處理，減少迴圈開銷並助向量化
    let chunks = data.chunks_exact(4);
    let remainder = chunks.remainder();
    for chunk in chunks {
        total += chunk[0] + chunk[1] + chunk[2] + chunk[3];
    }
    for &x in remainder {
        total += x;
    }
    total
}

// ============================================================
// Benchmark Group 1：比較不同加總實作
// ============================================================

/// 使用 BenchmarkGroup 比較同一功能的不同實作
fn bench_sum_comparison(c: &mut Criterion) {
    let mut group = c.benchmark_group("sum_implementations");

    // 測試不同輸入大小
    for size in [100, 1_000, 10_000, 100_000].iter() {
        let data: Vec<u64> = (0..*size as u64).collect();

        // 設定吞吐量：讓 criterion 顯示 elements/sec
        group.throughput(Throughput::Elements(*size as u64));

        // 為每種實作建立基準測試
        group.bench_with_input(
            BenchmarkId::new("iterator", size),
            &data,
            |b, data| {
                // black_box 防止編譯器優化掉結果
                b.iter(|| sum_iterator(black_box(data)))
            },
        );

        group.bench_with_input(
            BenchmarkId::new("manual_loop", size),
            &data,
            |b, data| {
                b.iter(|| sum_manual_loop(black_box(data)))
            },
        );

        group.bench_with_input(
            BenchmarkId::new("chunks", size),
            &data,
            |b, data| {
                b.iter(|| sum_chunks(black_box(data)))
            },
        );
    }
    group.finish();
}

// ============================================================
// Benchmark Group 2：HashMap hasher 比較
// ============================================================

/// 比較不同 hasher 的 HashMap 插入與查詢效能
fn bench_hashmap_hasher(c: &mut Criterion) {
    let mut group = c.benchmark_group("hashmap_hasher");
    let n = 10_000;

    // 預備測試資料
    let keys: Vec<u64> = (0..n).collect();

    // 標準 SipHash
    group.bench_function("std_siphash_insert", |b| {
        b.iter(|| {
            let mut map: HashMap<u64, u64> = HashMap::with_capacity(n as usize);
            for &k in &keys {
                map.insert(k, k * 2);
            }
            black_box(map)
        })
    });

    // 標準 SipHash 查詢
    group.bench_function("std_siphash_lookup", |b| {
        let mut map: HashMap<u64, u64> = HashMap::with_capacity(n as usize);
        for &k in &keys {
            map.insert(k, k * 2);
        }
        b.iter(|| {
            let mut sum: u64 = 0;
            for &k in &keys {
                sum += map.get(&k).unwrap_or(&0);
            }
            black_box(sum)
        })
    });

    // 注意：以下使用 ahash / rustc-hash 需要在 Cargo.toml 加入依賴
    // 此處以註解展示，實際專案中取消註解即可

    // ahash — 快速且具 DoS 安全性
    // group.bench_function("ahash_insert", |b| {
    //     use ahash::AHashMap;
    //     b.iter(|| {
    //         let mut map: AHashMap<u64, u64> = AHashMap::with_capacity(n as usize);
    //         for &k in &keys {
    //             map.insert(k, k * 2);
    //         }
    //         black_box(map)
    //     })
    // });

    // FxHash — 整數 key 極快（無 DoS 保護）
    // group.bench_function("fxhash_insert", |b| {
    //     use rustc_hash::FxHashMap;
    //     b.iter(|| {
    //         let mut map = FxHashMap::default();
    //         map.reserve(n as usize);
    //         for &k in &keys {
    //             map.insert(k, k * 2);
    //         }
    //         black_box(map)
    //     })
    // });

    group.finish();
}

// ============================================================
// Benchmark Group 3：String 配置策略比較
// ============================================================

fn bench_string_strategies(c: &mut Criterion) {
    let mut group = c.benchmark_group("string_strategies");
    let items: Vec<String> = (0..1000).map(|i| format!("item_{i}")).collect();

    // 不預分配
    group.bench_function("no_prealloc", |b| {
        b.iter(|| {
            let mut result = String::new();
            for item in &items {
                result.push_str(item);
                result.push(',');
            }
            black_box(result)
        })
    });

    // 預分配容量
    group.bench_function("with_capacity", |b| {
        b.iter(|| {
            let cap: usize = items.iter().map(|s| s.len() + 1).sum();
            let mut result = String::with_capacity(cap);
            for item in &items {
                result.push_str(item);
                result.push(',');
            }
            black_box(result)
        })
    });

    // 使用 join（標準庫最佳化實作）
    group.bench_function("slice_join", |b| {
        let refs: Vec<&str> = items.iter().map(|s| s.as_str()).collect();
        b.iter(|| {
            black_box(refs.join(","))
        })
    });

    group.finish();
}

// ============================================================
// Criterion 主進入點
// ============================================================

criterion_group!(
    benches,
    bench_sum_comparison,
    bench_hashmap_hasher,
    bench_string_strategies,
);
criterion_main!(benches);
