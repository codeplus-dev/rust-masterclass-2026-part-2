# Rust Masterclass Part 2 Grand Finale
## Enterprise Microservice (`axum_enterprise_api`)

Complete production-ready Rust backend built by **Code Plus** (`@codeplusdev`) uniting:
- **Tokio** Async Runtime + Cross-platform Graceful Shutdown (`Ctrl+C` & Unix `SIGTERM`)
- **Axum 0.7** Routing & Tower Middleware Route Isolation (`route_layer`)
- **SQLx 0.8 + PostgreSQL 16** Parameterized Queries & Startup Migrations
- **Argon2id + HMAC-SHA256 JWT** Stateless Cryptographic Security
- **thiserror + tracing** JSON Structured Observability & Sanitized `IntoResponse` Errors
- **Multi-Stage Docker & Docker Compose** Deployment

### Quick Start:
```bash
docker compose up -d db
cargo run --release
```

### Live Security & CRUD API Tests:
```bash
# 1. Protected endpoint blocked (401 Unauthorized):
curl -i http://127.0.0.1:3000/api/orders

# 2. Register user (201 Created + JWT):
curl -i -X POST http://127.0.0.1:3000/auth/register \
  -H "Content-Type: application/json" \
  -d '{"email":"dev@rust.dev","password":"RustProd2026!"}'

# 3. Login & extract Bearer JWT:
TOKEN=$(curl -s -X POST http://127.0.0.1:3000/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"dev@rust.dev","password":"RustProd2026!"}' | jq -r .access_token)

# 4. Create authenticated order (201 Created):
curl -i -X POST http://127.0.0.1:3000/api/orders \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $TOKEN" \
  -d '{"item":"Rust License","amount_cents":19900}'

# 5. List tenant orders & verify 404 on missing UUID:
curl -s http://127.0.0.1:3000/api/orders -H "Authorization: Bearer $TOKEN"
curl -i http://127.0.0.1:3000/api/orders/00000000-0000-0000-0000-000000000000 \
  -H "Authorization: Bearer $TOKEN"
```

