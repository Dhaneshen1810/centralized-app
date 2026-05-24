# centralized-auth

Monorepo for centralized authentication.

| Directory       | Stack              | Description        |
|-----------------|--------------------|--------------------|
| `auth-client/`  | Next.js            | Login UI           |
| `auth-service/` | Rust (Axum)        | Auth API backend   |

## Development

**Client** — from `auth-client/`:

```bash
pnpm install
pnpm dev
```

**Service** — from `auth-service/`:

```bash
cargo run
```

Copy `auth-service/.env.example` to `auth-service/.env` and configure secrets before running the service (`.env` is gitignored).
