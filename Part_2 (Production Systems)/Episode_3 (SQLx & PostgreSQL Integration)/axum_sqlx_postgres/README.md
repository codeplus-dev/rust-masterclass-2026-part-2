# Rust Masterclass Part 2: Episode 3
## Production Database Integration with SQLx & PostgreSQL

Welcome to **Episode 3** of the **Complete Rust Masterclass 2026** by **Code Plus** (`@codeplusdev`)!

### 1. Start PostgreSQL via Docker:
```bash
docker compose up -d
```

### 2. Run Migrations & Server:
```bash
cargo run --release
```

### 3. Test Live Endpoints:
```bash
# Create User (INSERT into PostgreSQL):
curl -X POST http://127.0.0.1:3000/api/users \
  -H "Content-Type: application/json" \
  -d '{"name": "Elena Rostova", "email": "elena@rust.dev"}'

# List Users (SELECT from PostgreSQL):
curl http://127.0.0.1:3000/api/users
```
