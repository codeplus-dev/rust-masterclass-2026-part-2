# 🦀 Code Plus — Rust Masterclass Part 2 (Production Systems)

> **Channel**: [Code Plus (@codeplusdev)](https://youtube.com/@codeplusdev?si=kKUUwAnURPBNbEiC)  
> **Series**: Rust Masterclass Part 2 — Production Backend Systems (Episodes 1 – 5 + Grand Finale Capstone)  
> **Repository**: [codeplus-dev/rust-masterclass-2026-part-2](https://github.com/codeplus-dev/rust-masterclass-2026-part-2)  
> **Part 1 (Core Fundamentals)**: [codeplus-dev/rust-masterclass-2026](https://github.com/codeplus-dev/rust-masterclass-2026)  
> **Capstone Project**: Enterprise Axum + PostgreSQL + JWT + Docker Microservice (`axum_enterprise_api`)

[![YouTube](https://img.shields.io/badge/YouTube-Code%20Plus-red?style=for-the-badge&logo=youtube&logoColor=white)](https://youtube.com/@codeplusdev?si=kKUUwAnURPBNbEiC)
[![Rust](https://img.shields.io/badge/Rust-Production_Systems-DEA584?style=for-the-badge&logo=rust&logoColor=black)](https://www.rust-lang.org/)
[![Part 1](https://img.shields.io/badge/Series-Part_1_Fundamentals-blue?style=for-the-badge)](https://github.com/codeplus-dev/rust-masterclass-2026)

---

## 📺 Part 2 (Production Systems) — Episode-by-Episode Breakdown

All six verified production backend projects live inside [`Part_2 (Production Systems)`](./Part_2%20(Production%20Systems)):

| Episode | Title & Folder | Crate | Key Concepts & Production Architecture |
| :---: | :--- | :--- | :--- |
| **01** | [**Episode 1: Async Foundations & Tokio**](./Part_2%20(Production%20Systems)/Episode_1%20(Async%20Foundations%20%26%20Tokio)/async_foundations) | `async_foundations` | Tokio multi-threaded runtime, `async/await` Futures, `tokio::join!`, green tasks vs OS threads, zero-blocking concurrency. |
| **02** | [**Episode 2: Production Web APIs with Axum**](./Part_2%20(Production%20Systems)/Episode_2%20(Production%20Web%20APIs%20with%20Axum)/axum_production_api) | `axum_production_api` | Axum 0.7 `Router`, JSON extractors, thread-safe `AppState`, REST CRUD API design. |
| **03** | [**Episode 3: SQLx & PostgreSQL Integration**](./Part_2%20(Production%20Systems)/Episode_3%20(SQLx%20%26%20PostgreSQL%20Integration)/axum_sqlx_postgres) | `axum_sqlx_postgres` | Docker PostgreSQL 16, compile-time checked SQLx queries, `PgPool`, schema migrations, `.sqlx` offline cache. |
| **04** | [**Episode 4: JWT Auth & Tower Middleware**](./Part_2%20(Production%20Systems)/Episode_4%20(JWT%20Auth%20%26%20Tower%20Middleware)/axum_jwt_auth) | `axum_jwt_auth` | Argon2id password hashing, HMAC-SHA256 JWT tokens, custom `require_auth` Tower middleware & `.route_layer()`. |
| **05** | [**Episode 5: Error Handling, Tracing & Shutdown**](./Part_2%20(Production%20Systems)/Episode_5%20(Error%20Handling%2C%20Tracing%20%26%20Shutdown)/axum_prod_observability) | `axum_prod_observability` | Centralized `AppError` (`IntoResponse`), structured JSON `tracing`, `Ctrl+C` / Unix `SIGTERM` request draining. |
| **06 (Finale)** | [**Episode 6 Grand Finale: Enterprise Microservice Capstone**](./Part_2%20(Production%20Systems)/Episode_6_Finale%20(Enterprise%20Microservice%20Capstone)/axum_enterprise_api) | `axum_enterprise_api` | Complete cloud-ready REST API: UUID schemas, SQLSTATE `23505` handling, tenant ownership isolation, multi-stage `<90MB` Docker build. |

---

## 💻 How to Run & Test

### Clone Repository
```bash
git clone https://github.com/codeplus-dev/rust-masterclass-2026-part-2.git
cd rust-masterclass-2026-part-2
```

### Run Any Individual Episode (Example: Episode 1 & Episode 2)
```bash
cd "Part_2 (Production Systems)/Episode_1 (Async Foundations & Tokio)/async_foundations"
cargo run
```

### Run Episode 6 Grand Finale Capstone (`axum_enterprise_api`)
```bash
cd "Part_2 (Production Systems)/Episode_6_Finale (Enterprise Microservice Capstone)/axum_enterprise_api"
docker compose up -d db
cargo run --release
```

*(See [`Part_2 (Production Systems)/Episode_6_Finale (Enterprise Microservice Capstone)/axum_enterprise_api/README.md`](./Part_2%20(Production%20Systems)/Episode_6_Finale%20(Enterprise%20Microservice%20Capstone)/axum_enterprise_api/README.md) for the complete end-to-end `curl` authentication and Order API test suite.)*

---

## 🔜 Next Series on Code Plus
Coming up next: **Distributed & Real-Time Rust Systems** (100% Open-Source & Local) — Sub-Millisecond Redis Caching & Rate Limiting, Live WebSockets, High-Speed gRPC (`Tonic`), Event Queues, Prometheus & Grafana!

## 🤝 Community & Support
- 📺 **YouTube**: Subscribe to **Code Plus** (`@codeplusdev`) → **[Subscribe on YouTube](https://youtube.com/@codeplusdev?si=kKUUwAnURPBNbEiC)**
- 🦀 **Missed Part 1?**: Check out [**Part 1: Core Rust Fundamentals (`rust-masterclass-2026`)**](https://github.com/codeplus-dev/rust-masterclass-2026)
- ⭐ **Star this repo**: If this masterclass helped you build production backends in Rust, please star this repository!

*Created with ❤️ by [Code Plus](https://youtube.com/@codeplusdev?si=kKUUwAnURPBNbEiC).*
