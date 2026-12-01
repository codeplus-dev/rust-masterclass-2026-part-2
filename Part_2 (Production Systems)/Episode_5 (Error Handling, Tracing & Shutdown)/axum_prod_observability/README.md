# Rust Masterclass Part 2: Episode 5
## Production Error Handling, Tracing & Graceful Shutdown

Welcome to **Episode 5** of the **Complete Rust Masterclass 2026** by **Code Plus** (`@codeplusdev`)!

### Run Server:
```bash
cargo run --release
```

### Live Observability & Error Testing:
```bash
# 1. Valid Order -> 200 OK + JSON Trace Span:
curl -i http://127.0.0.1:3000/api/orders/101

# 2. Invalid ID (0) -> 400 Bad Request JSON from AppError:
curl -i http://127.0.0.1:3000/api/orders/0

# 3. Missing ID (999) -> 404 Not Found JSON from AppError:
curl -i http://127.0.0.1:3000/api/orders/999
```
Press `Ctrl+C` in the terminal to trigger zero-downtime graceful request draining!
