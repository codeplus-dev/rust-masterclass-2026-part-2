# Rust Masterclass Part 2: Episode 2
## Production Web APIs with Axum Framework

Welcome to **Episode 2** of the **Complete Rust Masterclass 2026** by **Code Plus** (`@codeplusdev`)!

### How to Run:
```bash
cargo run --release
```

### Test Endpoints:
```bash
# Health Check:
curl http://127.0.0.1:3000/health

# Create User:
curl -X POST http://127.0.0.1:3000/api/users \
  -H "Content-Type: application/json" \
  -d '{"name": "Alex Carter", "email": "alex@rust.dev"}'
```
