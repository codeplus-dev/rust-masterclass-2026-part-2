//! Rust Masterclass Part 2: Episode 1
//! Topic: Async Rust & Tokio Runtime: Concurrency Demystified
//! YouTube Channel: Code Plus (@codeplusdev)

use std::time::Instant;
use tokio::time::{sleep, Duration};

/// Simulated asynchronous network operation (e.g. fetching user metadata from auth microservice)
async fn fetch_user_data(user_id: u32) -> String {
    println!("🔄 [Network] Requesting profile for user ID {}...", user_id);
    // Non-blocking sleep: yields control back to Tokio's work-stealing runtime
    sleep(Duration::from_millis(1000)).await;
    format!("User #{} (Sarah Connor - Devops Lead)", user_id)
}

/// Simulated asynchronous database query (e.g. fetching telemetry metrics)
async fn fetch_user_metrics(user_id: u32) -> Vec<String> {
    println!("📊 [Database] Querying telemetry metrics for user ID {}...", user_id);
    sleep(Duration::from_millis(1000)).await;
    vec![
        "Deployments: 48".to_string(),
        "Success Rate: 99.8%".to_string(),
        "Active Pods: 12".to_string(),
    ]
}

#[tokio::main]
async fn main() {
    println!("==========================================================");
    println!("🦀 Code Plus | Rust Masterclass Part 2: Episode 1");
    println!("⚡ Topic: Async Rust & Tokio Concurrency Benchmark");
    println!("==========================================================
");

    println!("🚀 Starting concurrent execution with tokio::join!...
");
    let start = Instant::now();

    // tokio::join! runs multiple futures concurrently on the same task/thread without blocking
    let (profile, metrics) = tokio::join!(
        fetch_user_data(101),
        fetch_user_metrics(101)
    );

    let elapsed = start.elapsed();

    println!("
----------------------------------------------------------");
    println!("✅ Profile Received: {}", profile);
    println!("📈 Metrics Received: {:?}", metrics);
    println!("----------------------------------------------------------");
    println!("⏱️  Total Elapsed Time: {:?}", elapsed);
    println!("
⚡ Concurrency Benchmark:");
    println!("   - Sequential (blocking) expected: ~2000 ms");
    println!("   - Tokio concurrent actual:        {:?} (~1000 ms)", elapsed);
    println!("   - Performance Speedup:            ~2.0x!");
    println!("==========================================================");
}
