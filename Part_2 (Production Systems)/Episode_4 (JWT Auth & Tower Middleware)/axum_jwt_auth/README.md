# Rust Masterclass Part 2: Episode 4
## JWT Authentication & Custom Axum Middleware

Welcome to **Episode 4** of the **Complete Rust Masterclass 2026** by **Code Plus** (`@codeplusdev`)!

### Run Server:
```bash
cargo run --release
```

### Live Security Verification:
```bash
# 1. Protected route without token -> 401 Unauthorized:
curl -i http://127.0.0.1:3000/api/profile

# 2. Login with Argon2-verified credentials -> Returns signed JWT:
curl -X POST http://127.0.0.1:3000/login \
  -H "Content-Type: application/json" \
  -d '{"email":"elena@rust.dev","password":"rust_prod_2026"}'

# 3. Access protected profile with Bearer JWT -> 200 OK:
curl -i http://127.0.0.1:3000/api/profile \
  -H "Authorization: Bearer <YOUR_JWT_TOKEN>"
```
