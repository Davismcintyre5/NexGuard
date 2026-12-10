use sqlx::PgPool;
use uuid::Uuid;
use crate::db::models::User;

pub async fn find_by_email(pool: &PgPool, email: &str) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as!(
        User,
        r#"SELECT id, email, password_hash, is_admin, is_verified, created_at, updated_at FROM users WHERE email = $1"#,
        email
    )
    .fetch_optional(pool)
    .await
}

pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as!(
        User,
        r#"SELECT id, email, password_hash, is_admin, is_verified, created_at, updated_at FROM users WHERE id = $1"#,
        id
    )
    .fetch_optional(pool)
    .await
}

pub async fn create_user(pool: &PgPool, email: &str, password_hash: &str) -> Result<Uuid, sqlx::Error> {
    let row = sqlx::query!(
        r#"
        INSERT INTO users (email, password_hash, is_verified) 
        VALUES ($1, $2, false) 
        RETURNING id
        "#,
        email,
        password_hash
    )
    .fetch_one(pool)
    .await?;

    Ok(row.id)
}

pub async fn verify_user(pool: &PgPool, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"UPDATE users SET is_verified = true, updated_at = NOW() WHERE id = $1"#,
        id
    )
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn update_password(pool: &PgPool, user_id: Uuid, new_hash: &str) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"UPDATE users SET password_hash = $1, updated_at = NOW() WHERE id = $2"#,
        new_hash,
        user_id
    )
    .execute(pool)
    .await?;
    Ok(())
}