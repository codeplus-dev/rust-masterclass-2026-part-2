# 🦀 Rust Masterclass — Part 2 (Production Systems)

> **Channel**: [Code Plus (@codeplusdev)](https://youtube.com/@codeplusdev)  
> **Track**: Part 2 — Building Production Cloud Backends in Rust (Episodes 1 – 5 + Grand Finale Capstone)  
> **Repository**: [codeplus-dev/rust-masterclass-2026-part-2](https://github.com/codeplus-dev/rust-masterclass-2026-part-2)  
> **Part 1 Repository**: [codeplus-dev/rust-masterclass-2026](https://github.com/codeplus-dev/rust-masterclass-2026)

---

## 📺 Part 2 Episode-by-Episode Projects

| Episode | Folder | Crate | Key Technologies Taught |
| :---: | :--- | :--- | :--- |
| **01** | [Episode_1 (Async Foundations & Tokio)](./Episode_1%20(Async%20Foundations%20%26%20Tokio)/async_foundations) | `async_foundations` | Tokio runtime, `async/await`, `tokio::join!`, green tasks vs OS threads. |
| **02** | [Episode_2 (Production Web APIs with Axum)](./Episode_2%20(Production%20Web%20APIs%20with%20Axum)/axum_production_api) | `axum_production_api` | Axum 0.7 `Router`, JSON extractors, shared state, REST CRUD design. |
| **03** | [Episode_3 (SQLx & PostgreSQL Integration)](./Episode_3%20(SQLx%20%26%20PostgreSQL%20Integration)/axum_sqlx_postgres) | `axum_sqlx_postgres` | Docker Postgres 16, SQLx migrations, `PgPool`, parameterized queries. |
| **04** | [Episode_4 (JWT Auth & Tower Middleware)](./Episode_4%20(JWT%20Auth%20%26%20Tower%20Middleware)/axum_jwt_auth) | `axum_jwt_auth` | Argon2id password hashing, HMAC-SHA256 JWTs, custom Tower auth guards. |
| **05** | [Episode_5 (Error Handling, Tracing & Shutdown)](./Episode_5%20(Error%20Handling%2C%20Tracing%20%26%20Shutdown)/axum_prod_observability) | `axum_prod_observability` | Unified `AppError` + `IntoResponse`, JSON `tracing`, SIGTERM / `Ctrl+C` draining. |
| **06 (Finale)** | [Episode_6_Finale (Enterprise Microservice Capstone)](./Episode_6_Finale%20(Enterprise%20Microservice%20Capstone)/axum_enterprise_api) | `axum_enterprise_api` | Complete Enterprise API uniting Tokio, Axum, SQLx, JWT, Tracing & Multi-Stage Docker (`<90MB`). |

---

## 🚀 Quick Start — Grand Finale Capstone (`axum_enterprise_api`)

```bash
cd "Episode_6_Finale (Enterprise Microservice Capstone)/axum_enterprise_api"
docker compose up -d db
cargo run --release
```

See each episode directory's `README.md` for full `curl` test commands and verification steps!
