use sqlx::PgPool;
use uuid::Uuid;
use crate::db::models::ApiKey;

pub async fn get_keys_for_user(pool: &PgPool, user_id: Uuid) -> Result<Vec<ApiKey>, sqlx::Error> {
    sqlx::query_as!(
        ApiKey,
        r#"
        SELECT id, user_id, key_prefix, key_hash, label, created_at, revoked_at 
        FROM api_keys 
        WHERE user_id = $1 AND revoked_at IS NULL
        ORDER BY created_at DESC
        "#,
        user_id
    )
    .fetch_all(pool)
    .await
}

pub async fn create_api_key(
    pool: &PgPool, 
    user_id: Uuid, 
    key_prefix: &str, 
    key_hash: &str, 
    label: &str
) -> Result<Uuid, sqlx::Error> {
    let row = sqlx::query!(
        r#"
        INSERT INTO api_keys (user_id, key_prefix, key_hash, label) 
        VALUES ($1, $2, $3, $4) 
        RETURNING id
        "#,
        user_id,
        key_prefix,
        key_hash,
        label
    )
    .fetch_one(pool)
    .await?;

    Ok(row.id)
}

pub async fn revoke_key(pool: &PgPool, user_id: Uuid, key_id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        r#"
        UPDATE api_keys 
        SET revoked_at = NOW() 
        WHERE id = $1 AND user_id = $2 AND revoked_at IS NULL
        "#,
        key_id,
        user_id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}