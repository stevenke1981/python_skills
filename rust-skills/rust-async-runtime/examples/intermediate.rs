// rust-async-runtime — Intermediate 範例
// 展示：mpsc + oneshot channel 通訊、select! 多路複用、broadcast 廣播
// Edition: 2024
// 依賴: tokio = { version = "1.44", features = ["full"] }

use std::time::Duration;
use tokio::sync::{broadcast, mpsc, oneshot};

// ──────────────────────────────────────────────
// 1. mpsc + oneshot：請求-回應模式（Actor 風格）
// ──────────────────────────────────────────────

/// 傳給工作者的命令，附帶回傳通道
enum Command {
    /// 取得目前計數值
    Get { respond_to: oneshot::Sender<u64> },
    /// 增加計數值
    Increment { amount: u64 },
}

/// 工作者：持有狀態，透過 channel 接收命令
async fn counter_worker(mut rx: mpsc::Receiver<Command>) {
    let mut count: u64 = 0;

    // 持續接收命令直到所有發送端被 drop
    while let Some(cmd) = rx.recv().await {
        match cmd {
            Command::Get { respond_to } => {
                // 回傳目前計數值；忽略接收端已斷線的情況
                let _ = respond_to.send(count);
            }
            Command::Increment { amount } => {
                count += amount;
                println!("[工作者] 計數值增加 {amount}，目前: {count}");
            }
        }
    }
    println!("[工作者] channel 已關閉，結束");
}

/// 展示 mpsc + oneshot 通訊
async fn demo_actor_pattern() {
    println!("=== Actor 模式：mpsc + oneshot ===");

    let (tx, rx) = mpsc::channel::<Command>(32);
    let worker = tokio::spawn(counter_worker(rx));

    // 發送遞增命令
    for i in 1..=3 {
        tx.send(Command::Increment { amount: i }).await.expect("發送失敗");
    }

    // 發送查詢命令，透過 oneshot 取得回應
    let (resp_tx, resp_rx) = oneshot::channel();
    tx.send(Command::Get { respond_to: resp_tx }).await.expect("發送失敗");
    let current = resp_rx.await.expect("工作者已斷線");
    println!("查詢結果: {current}"); // 應印出 6（1+2+3）

    // 關閉 channel
    drop(tx);
    worker.await.expect("工作者 panic");
}

// ──────────────────────────────────────────────
// 2. select! 多路複用
// ──────────────────────────────────────────────

/// 展示 select! 同時等待多個 Future
async fn demo_select() {
    println!("\n=== select! 多路複用 ===");

    let (tx, mut rx) = mpsc::channel::<String>(10);

    // 生產者：延遲後發送資料
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(200)).await;
        tx.send("來自生產者的訊息".to_string()).await.ok();
    });

    // 使用 select! 競爭：channel 接收 vs 超時
    let mut interval = tokio::time::interval(Duration::from_millis(100));
    let deadline = tokio::time::sleep(Duration::from_millis(500));
    tokio::pin!(deadline);

    loop {
        tokio::select! {
            // 分支 1：收到 channel 訊息
            Some(msg) = rx.recv() => {
                println!("收到訊息: {msg}");
            }
            // 分支 2：定時器觸發
            _ = interval.tick() => {
                println!("定時器 tick: {:?}", std::time::Instant::now());
            }
            // 分支 3：截止時間到達，跳出迴圈
            _ = &mut deadline => {
                println!("已達截止時間，結束 select 迴圈");
                break;
            }
        }
    }
}

// ──────────────────────────────────────────────
// 3. broadcast channel：事件廣播
// ──────────────────────────────────────────────

/// 展示 broadcast channel 一對多通訊
async fn demo_broadcast() {
    println!("\n=== broadcast channel ===");

    // 建立容量為 16 的 broadcast channel
    let (tx, _) = broadcast::channel::<String>(16);

    // 啟動 3 個訂閱者
    let mut handles = Vec::new();
    for id in 0..3 {
        let mut rx = tx.subscribe();
        handles.push(tokio::spawn(async move {
            while let Ok(msg) = rx.recv().await {
                println!("[訂閱者-{id}] 收到: {msg}");
            }
            println!("[訂閱者-{id}] 廣播結束");
        }));
    }

    // 廣播訊息
    for i in 0..3 {
        tx.send(format!("事件-{i}")).expect("無訂閱者");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    // 關閉發送端
    drop(tx);

    // 等待所有訂閱者完成
    for h in handles {
        h.await.expect("訂閱者 panic");
    }
}

#[tokio::main]
async fn main() {
    demo_actor_pattern().await;
    demo_select().await;
    demo_broadcast().await;
}
