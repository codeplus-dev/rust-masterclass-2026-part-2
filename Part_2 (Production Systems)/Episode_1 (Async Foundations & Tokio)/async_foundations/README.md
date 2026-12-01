# Rust Masterclass Part 2: Episode 1
## Async Rust & Tokio Runtime: Concurrency Demystified

Welcome to **Part 2** of the **Complete Rust Masterclass 2026** by **Code Plus** (`@codeplusdev`)!

### How to Run:
```bash
cargo check
cargo run --release
```

### Benchmark Results:
- **Sequential**: ~2000 ms
- **Tokio Concurrent (`tokio::join!`)**: ~1000 ms
- **Speedup**: **2.0x** with Zero Thread Blocking!
