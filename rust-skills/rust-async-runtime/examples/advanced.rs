// rust-async-runtime — Advanced 範例
// 展示：graceful shutdown（CancellationToken）、async stream 處理、
//       Semaphore 限流、watch channel 狀態監控
// Edition: 2024
// 依賴: tokio = { version = "1.44", features = ["full"] }
//        tokio-stream = "0.1"
//        tokio-util = "0.7"

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, watch, Semaphore};
use tokio::task::JoinSet;
use tokio_stream::wrappers::ReceiverStream;
use tokio_stream::StreamExt;
use tokio_util::sync::CancellationToken;

// ──────────────────────────────────────────────
// 1. CancellationToken 優雅關閉
// ──────────────────────────────────────────────

/// 模擬一個長駐背景服務
async fn background_service(id: u32, token: CancellationToken) {
    let mut interval = tokio::time::interval(Duration::from_millis(200));
    loop {
        tokio::select! {
            // 當 token 被取消時，進入清理流程
            _ = token.cancelled() => {
                println!("[服務-{id}] 收到關閉訊號，清理資源中...");
                tokio::time::sleep(Duration::from_millis(50)).await;
                println!("[服務-{id}] 清理完成");
                return;
            }
            _ = interval.tick() => {
                println!("[服務-{id}] 工作中...");
            }
        }
    }
}

/// 展示 CancellationToken 協調多服務關閉
async fn demo_graceful_shutdown() {
    println!("=== CancellationToken 優雅關閉 ===");

    let token = CancellationToken::new();
    let mut set = JoinSet::new();

    // 啟動 3 個背景服務，共用同一個 token
    for id in 0..3 {
        // child_token 會在 parent token 取消時一同取消
        let child = token.child_token();
        set.spawn(background_service(id, child));
    }

    // 模擬：執行一段時間後發起關閉
    tokio::time::sleep(Duration::from_millis(500)).await;
    println!("發起 graceful shutdown...");
    token.cancel(); // 通知所有持有此 token 的任務

    // 等待所有任務完成清理
    while let Some(result) = set.join_next().await {
        result.expect("服務任務 panic");
    }
    println!("所有服務已安全關閉\n");
}

// ──────────────────────────────────────────────
// 2. Async Stream 處理管線
// ──────────────────────────────────────────────

/// 資料處理管線：生產 → 過濾 → 轉換 → 消費
async fn demo_stream_pipeline() {
    println!("=== Async Stream 處理管線 ===");

    // 生產者：透過 mpsc 發送原始資料
    let (tx, rx) = mpsc::channel::<i64>(64);
    tokio::spawn(async move {
        for i in 0..20 {
            if tx.send(i).await.is_err() { break; }
            tokio::time::sleep(Duration::from_millis(30)).await;
        }
        // tx drop → stream 結束
    });

    // 建構 stream 處理管線
    let processed: Vec<String> = ReceiverStream::new(rx)
        .filter(|&n| n % 2 == 0)         // 只保留偶數
        .map(|n| n * n)                   // 平方
        .take(5)                          // 最多取 5 筆
        .map(|n| format!("結果={n}"))     // 格式化
        .collect()                        // 收集成 Vec
        .await;

    for item in &processed {
        println!("  {item}");
    }
    println!("管線處理完成，共 {} 筆\n", processed.len());
}

// ──────────────────────────────────────────────
// 3. Semaphore 限流（Rate Limiting）
// ──────────────────────────────────────────────

/// 模擬 API 呼叫
async fn call_api(id: u32) -> String {
    tokio::time::sleep(Duration::from_millis(150)).await;
    format!("API 回應 #{id}")
}

/// 使用 Semaphore 限制併發 API 呼叫數量
async fn demo_rate_limiting() {
    println!("=== Semaphore 限流 ===");

    // 最多同時 3 個併發請求
    let semaphore = Arc::new(Semaphore::new(3));
    let mut set = JoinSet::new();
    let start = std::time::Instant::now();

    // 發起 10 個 API 呼叫
    for id in 0..10 {
        let sem = semaphore.clone();
        set.spawn(async move {
            // 取得許可——超過上限時會等待
            let _permit = sem.acquire().await.expect("semaphore 已關閉");
            let result = call_api(id).await;
            println!("  [{:>4?}] {result}", start.elapsed());
            // _permit drop → 自動歸還許可
        });
    }

    while let Some(result) = set.join_next().await {
        result.expect("API 任務 panic");
    }
    println!("全部完成，總耗時: {:?}\n", start.elapsed());
}

// ──────────────────────────────────────────────
// 4. watch channel 狀態監控
// ──────────────────────────────────────────────

/// 使用 watch channel 監控共享設定變更
async fn demo_watch_config() {
    println!("=== watch channel 狀態監控 ===");

    #[derive(Clone, Debug)]
    struct AppConfig {
        max_connections: u32,
        debug_mode: bool,
    }

    let initial = AppConfig { max_connections: 10, debug_mode: false };
    let (config_tx, config_rx) = watch::channel(initial);

    // 監控者 1
    let mut rx1 = config_rx.clone();
    let watcher1 = tokio::spawn(async move {
        // changed() 等待值被修改
        while rx1.changed().await.is_ok() {
            let config = rx1.borrow();
            println!("[監控者-1] 設定更新: max_conn={}, debug={}", config.max_connections, config.debug_mode);
        }
    });

    // 監控者 2
    let mut rx2 = config_rx.clone();
    let watcher2 = tokio::spawn(async move {
        while rx2.changed().await.is_ok() {
            let config = rx2.borrow();
            println!("[監控者-2] 設定更新: max_conn={}, debug={}", config.max_connections, config.debug_mode);
        }
    });

    // 模擬動態修改設定
    tokio::time::sleep(Duration::from_millis(100)).await;
    config_tx.send(AppConfig { max_connections: 50, debug_mode: true }).expect("發送失敗");

    tokio::time::sleep(Duration::from_millis(100)).await;
    config_tx.send(AppConfig { max_connections: 100, debug_mode: false }).expect("發送失敗");

    tokio::time::sleep(Duration::from_millis(100)).await;
    // 關閉發送端
    drop(config_tx);
    let _ = watcher1.await;
    let _ = watcher2.await;
    println!("設定監控結束\n");
}

#[tokio::main]
async fn main() {
    demo_graceful_shutdown().await;
    demo_stream_pipeline().await;
    demo_rate_limiting().await;
    demo_watch_config().await;
}
