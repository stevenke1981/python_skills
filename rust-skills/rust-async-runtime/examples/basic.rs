// rust-async-runtime — Basic 範例
// 展示：async/await 基本用法、tokio::spawn 啟動任務、JoinSet 併發管理
// Edition: 2024
// 依賴: tokio = { version = "1.44", features = ["full"] }

use std::time::{Duration, Instant};
use tokio::task::JoinSet;

/// 模擬一個非同步 I/O 操作（例如 HTTP 請求）
async fn fetch_data(id: u32, delay_ms: u64) -> String {
    // 非阻塞等待——不會佔用 executor 執行緒
    tokio::time::sleep(Duration::from_millis(delay_ms)).await;
    format!("資料-{id}")
}

/// 展示單一任務的 spawn 與 await
async fn demo_single_spawn() {
    println!("=== 單一任務 spawn ===");

    // tokio::spawn 將 future 提交給 runtime，回傳 JoinHandle
    let handle = tokio::spawn(async {
        fetch_data(1, 100).await
    });

    // .await JoinHandle 取得結果，注意要處理 JoinError（任務可能 panic）
    match handle.await {
        Ok(data) => println!("收到: {data}"),
        Err(e) => eprintln!("任務失敗: {e}"),
    }
}

/// 展示使用 JoinSet 管理多個併發任務
async fn demo_join_set() {
    println!("\n=== JoinSet 併發任務 ===");
    let start = Instant::now();

    let mut set = JoinSet::new();

    // 啟動 5 個任務，各自需要不同時間
    for i in 0..5 {
        let delay = 100 + i * 50; // 100ms, 150ms, 200ms, ...
        set.spawn(async move {
            fetch_data(i, delay).await
        });
    }

    // 依完成順序逐一取得結果（不保證與啟動順序相同）
    while let Some(result) = set.join_next().await {
        match result {
            Ok(data) => println!("完成: {data}"),
            Err(e) => eprintln!("任務錯誤: {e}"),
        }
    }

    // 因為併發執行，總時間約為最慢任務的耗時（~300ms）而非總和
    println!("全部完成，耗時: {:?}", start.elapsed());
}

/// 展示 spawn_blocking 處理 CPU 密集或同步阻塞操作
async fn demo_spawn_blocking() {
    println!("\n=== spawn_blocking ===");

    // 將同步阻塞操作丟到專用執行緒池，避免阻塞 async executor
    let result = tokio::task::spawn_blocking(|| {
        // 模擬 CPU 密集計算
        let sum: u64 = (1..=1_000_000).sum();
        sum
    })
    .await
    .expect("spawn_blocking 任務失敗");

    println!("計算結果: {result}");
}

#[tokio::main]
async fn main() {
    demo_single_spawn().await;
    demo_join_set().await;
    demo_spawn_blocking().await;
}
