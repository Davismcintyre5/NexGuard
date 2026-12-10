use sqlx::PgPool;
use uuid::Uuid;
use sqlx::Row;

pub async fn create_pending_payment(
    pool: &PgPool,
    user_id: Uuid,
    plan_id: Uuid,
    amount: f64,
    currency: &str,
    provider: &str,
    transaction_id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO payments (user_id, plan_id, amount, currency, provider, transaction_id, status)
        VALUES ($1, $2, $3, $4, $5, $6, 'pending')
        "#,
    )
    .bind(user_id)
    .bind(plan_id)
    .bind(amount)
    .bind(currency)
    .bind(provider)
    .bind(transaction_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn settle_pending_payment(
    pool: &PgPool,
    provider: &str,
    transaction_id: &str,
    status: &str,
    provider_ref: Option<&str>,
    verified_amount: Option<f64>,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let payment = sqlx::query(
        r#"
        SELECT user_id, plan_id, amount::float8 AS amount, status
        FROM payments
        WHERE provider = $1 AND transaction_id = $2
        FOR UPDATE
        "#,
    )
    .bind(provider)
    .bind(transaction_id)
    .fetch_optional(&mut *tx)
    .await?;

    let Some(payment) = payment else {
        tx.rollback().await?;
        return Ok(false);
    };

    let current_status: String = payment.try_get("status")?;
    if current_status != "pending" {
        tx.commit().await?;
        return Ok(false);
    }

    let user_id: Uuid = payment.try_get("user_id")?;
    let plan_id: Option<Uuid> = payment.try_get("plan_id")?;
    let amount: f64 = payment.try_get("amount")?;
    if verified_amount.is_some_and(|verified| (amount - verified).abs() > 0.01) {
        tx.rollback().await?;
        return Ok(false);
    }

    sqlx::query(
        r#"
        UPDATE payments
        SET status = $1, provider_ref = $2
        WHERE provider = $3 AND transaction_id = $4
        "#,
    )
    .bind(status)
    .bind(provider_ref)
    .bind(provider)
    .bind(transaction_id)
    .execute(&mut *tx)
    .await?;

    if status == "success" {
        let Some(plan_id) = plan_id else {
            tx.rollback().await?;
            return Ok(false);
        };

        sqlx::query("SELECT id FROM users WHERE id = $1 FOR UPDATE")
            .bind(user_id)
            .fetch_one(&mut *tx)
            .await?;

        let updated = sqlx::query(
            r#"
            UPDATE subscriptions
            SET status = 'active', plan_id = $1, trial_expires_at = NULL,
                provider = $2, provider_ref = $3, updated_at = NOW()
            WHERE id = (
                SELECT id FROM subscriptions
                WHERE user_id = $4
                ORDER BY updated_at DESC
                LIMIT 1
            )
            "#,
        )
        .bind(plan_id)
        .bind(provider)
        .bind(provider_ref)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;

        if updated.rows_affected() == 0 {
            sqlx::query(
                r#"
                INSERT INTO subscriptions (user_id, status, plan_id, provider, provider_ref)
                VALUES ($1, 'active', $2, $3, $4)
                "#,
            )
            .bind(user_id)
            .bind(plan_id)
            .bind(provider)
            .bind(provider_ref)
            .execute(&mut *tx)
            .await?;
        }
    }

    tx.commit().await?;
    Ok(true)
}

pub async fn log_payment(
    pool: &PgPool,
    user_id: Uuid,
    amount: f64,
    currency: &str,
    provider: &str,
    transaction_id: &str,
    status: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        INSERT INTO payments (user_id, amount, currency, provider, transaction_id, status)
        VALUES ($1, $2::float8, $3, $4, $5, $6)
        "#,
        user_id, amount, currency, provider, transaction_id, status
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_all_payments(pool: &PgPool) -> Result<Vec<serde_json::Value>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"
        SELECT p.id, p.amount::float8 as "amount!", p.currency, p.provider, p.transaction_id, p.status, p.created_at, u.email
        FROM payments p
        JOIN users u ON p.user_id = u.id
        ORDER BY p.created_at DESC
        LIMIT 100
        "#
    )
    .fetch_all(pool)
    .await?;

    let list = rows.into_iter().map(|r| serde_json::json!({
        "id": r.id,
        "email": r.email,
        "amount": r.amount,
        "currency": r.currency,
        "provider": r.provider,
        "transaction_id": r.transaction_id,
        "status": r.status,
        "created_at": r.created_at
    })).collect();

    Ok(list)
}

pub async fn delete_payment(pool: &PgPool, payment_id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM payments WHERE id = $1")
        .bind(payment_id)
        .execute(pool)
        .await?;

    Ok(result.rows_affected() > 0)
}