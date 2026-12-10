use sqlx::PgPool;
use uuid::Uuid;
use crate::db::models::Subscription;

pub async fn get_active_by_user(pool: &PgPool, user_id: Uuid) -> Result<Option<Subscription>, sqlx::Error> {
    sqlx::query_as!(
        Subscription,
        r#"
        SELECT s.id, s.user_id, s.status, s.trial_expires_at, s.provider, s.provider_ref,
               s.plan_id, p.name AS "plan_name?", s.updated_at
        FROM subscriptions s
        LEFT JOIN plans p ON p.id = s.plan_id
        WHERE s.user_id = $1
        ORDER BY s.updated_at DESC
        LIMIT 1
        "#,
        user_id
    )
    .fetch_optional(pool)
    .await
}

pub async fn create_trial(pool: &PgPool, user_id: Uuid, expires_at: chrono::DateTime<chrono::Utc>) -> Result<Uuid, sqlx::Error> {
    let row = sqlx::query!(
        r#"
        INSERT INTO subscriptions (user_id, status, trial_expires_at) 
        VALUES ($1, 'trialing', $2) 
        RETURNING id
        "#,
        user_id,
        expires_at
    )
    .fetch_one(pool)
    .await?;

    Ok(row.id)
}