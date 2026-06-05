use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use chrono::{DateTime, Utc};

use crate::schema::{AuthorizationCode, Session, User};

pub async fn connect(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await
}

pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::migrate!("./migrations").run(pool).await?;
    Ok(())
}

pub async fn insert_user(pool: &PgPool, name: &str, pin_hash: &str) -> Result<User, sqlx::Error> {
    let row = sqlx::query(
        r#"
        INSERT INTO users (name, pin_hash)
        VALUES ($1, $2)
        RETURNING id, name, pin_hash, created_at
        "#,
    )
    .bind(name)
    .bind(pin_hash)
    .fetch_one(pool)
    .await?;

    Ok(row_to_user(&row))
}

pub async fn find_user_by_name(pool: &PgPool, name: &str) -> Result<Option<User>, sqlx::Error> {
    let row = sqlx::query(
        r#"
        SELECT id, name, pin_hash, created_at
        FROM users
        WHERE name = $1
        "#,
    )
    .bind(name)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|r| row_to_user(&r)))
}

pub async fn find_user_by_id(pool: &PgPool, user_id: Uuid) -> Result<Option<User>, sqlx::Error> {
    let row = sqlx::query(
        r#"
        SELECT id, name, pin_hash, created_at
        FROM users
        WHERE id = $1
        "#,
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|r| row_to_user(&r)))
}

pub async fn list_users(pool: &PgPool) -> Result<Vec<User>, sqlx::Error> {
    let rows = sqlx::query(
        r#"
        SELECT id, name, pin_hash, created_at
        FROM users
        ORDER BY created_at ASC
        "#,
    )
    .fetch_all(pool)
    .await?;

    Ok(rows.iter().map(row_to_user).collect())
}

pub async fn insert_session(
    pool: &PgPool,
    user_id: Uuid,
    expires_at: DateTime<Utc>,
) -> Result<Session, sqlx::Error> {
    let row = sqlx::query(
        r#"
        INSERT INTO sessions (user_id, expires_at)
        VALUES ($1, $2)
        RETURNING id, user_id, expires_at, created_at
        "#,
    )
    .bind(user_id)
    .bind(expires_at)
    .fetch_one(pool)
    .await?;

    Ok(row_to_session(&row))
}

pub async fn find_session_by_id(
    pool: &PgPool,
    session_id: Uuid,
) -> Result<Option<Session>, sqlx::Error> {
    let row = sqlx::query(
        r#"
        SELECT id, user_id, expires_at, created_at
        FROM sessions
        WHERE id = $1
        "#,
    )
    .bind(session_id)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|r| row_to_session(&r)))
}

pub async fn insert_authorization_code(
    pool: &PgPool,
    client_id: &str,
    user_id: Uuid,
    session_id: Uuid,
    expires_at: DateTime<Utc>,
) -> Result<AuthorizationCode, sqlx::Error> {
    let row = sqlx::query(
        r#"
        INSERT INTO authorization_codes (client_id, user_id, session_id, expires_at)
        VALUES ($1, $2, $3, $4)
        RETURNING code, client_id, user_id, session_id, expires_at, created_at, used_at
        "#,
    )
    .bind(client_id)
    .bind(user_id)
    .bind(session_id)
    .bind(expires_at)
    .fetch_one(pool)
    .await?;

    Ok(row_to_authorization_code(&row))
}

pub async fn consume_authorization_code(
    pool: &PgPool,
    client_id: &str,
    code: Uuid,
) -> Result<Option<AuthorizationCode>, sqlx::Error> {
    let row = sqlx::query(
        r#"
        UPDATE authorization_codes
        SET used_at = NOW()
        WHERE code = $1
            AND client_id = $2
            AND used_at IS NULL
            AND expires_at > NOW()
        RETURNING code, client_id, user_id, session_id, expires_at, created_at, used_at
        "#,
    )
    .bind(code)
    .bind(client_id)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|r| row_to_authorization_code(&r)))
}

fn row_to_user(row: &sqlx::postgres::PgRow) -> User {
    User {
        id: row.get("id"),
        name: row.get("name"),
        pin_hash: row.get("pin_hash"),
        created_at: row.get("created_at"),
    }
}

fn row_to_session(row: &sqlx::postgres::PgRow) -> Session {
    Session {
        id: row.get("id"),
        user_id: row.get("user_id"),
        expires_at: row.get("expires_at"),
        created_at: row.get("created_at"),
    }
}

fn row_to_authorization_code(row: &sqlx::postgres::PgRow) -> AuthorizationCode {
    AuthorizationCode {
        code: row.get("code"),
        client_id: row.get("client_id"),
        user_id: row.get("user_id"),
        session_id: row.get("session_id"),
        expires_at: row.get("expires_at"),
        created_at: row.get("created_at"),
        used_at: row.get("used_at"),
    }
}
