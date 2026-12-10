use sqlx::PgPool;
use uuid::Uuid;

pub async fn get_all_api_keys(pool: &PgPool) -> Result<Vec<serde_json::Value>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"
        SELECT k.id, k.key_prefix, k.label, k.created_at, k.revoked_at, u.email
        FROM api_keys k
        JOIN users u ON k.user_id = u.id
        ORDER BY k.created_at DESC
        LIMIT 100
        "#
    )
    .fetch_all(pool)
    .await?;

    let list = rows.into_iter().map(|r| serde_json::json!({
        "id": r.id,
        "prefix": r.key_prefix,
        "label": r.label,
        "email": r.email,
        "created_at": r.created_at,
        "revoked_at": r.revoked_at
    })).collect();

    Ok(list)
}

pub async fn force_revoke_key(pool: &PgPool, key_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"UPDATE api_keys SET revoked_at = NOW() WHERE id = $1"#,
        key_id
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_all_subscriptions(pool: &PgPool) -> Result<Vec<serde_json::Value>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"
        SELECT s.id, s.status, s.trial_expires_at, s.provider, u.email
        FROM subscriptions s
        JOIN users u ON s.user_id = u.id
        ORDER BY s.updated_at DESC
        LIMIT 100
        "#
    )
    .fetch_all(pool)
    .await?;

    let list = rows.into_iter().map(|r| serde_json::json!({
        "id": r.id,
        "email": r.email,
        "status": r.status,
        "trial_expires_at": r.trial_expires_at,
        "provider": r.provider
    })).collect();

    Ok(list)
}

pub async fn get_users_with_plans(pool: &PgPool) -> Result<Vec<serde_json::Value>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"
        SELECT 
            u.id, u.email, u.is_admin, u.is_verified, u.created_at,
            s.status as "sub_status?", 
            pl.name as "plan_name?"
        FROM users u
        LEFT JOIN subscriptions s ON u.id = s.user_id
        LEFT JOIN plans pl ON s.plan_id = pl.id
        ORDER BY u.created_at DESC
        LIMIT 100
        "#
    )
    .fetch_all(pool)
    .await?;

    let list = rows.into_iter().map(|r| serde_json::json!({
        "id": r.id,
        "email": r.email,
        "is_admin": r.is_admin,
        "is_verified": r.is_verified,
        "created_at": r.created_at,
        "plan": r.plan_name.unwrap_or_else(|| "None".to_string()),
        "subscription_status": r.sub_status.unwrap_or_else(|| "None".to_string())
    })).collect();

    Ok(list)
}

// Deleting a user cascades to subscriptions, keys, and payments.
pub async fn hard_delete_user(pool: &PgPool, user_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query!(r#"DELETE FROM users WHERE id = $1"#, user_id)
        .execute(pool)
        .await?;
    Ok(())
}