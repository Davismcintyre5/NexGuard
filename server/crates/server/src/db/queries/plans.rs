use sqlx::PgPool;
use uuid::Uuid;
use crate::db::models::Plan;

pub async fn list_plans(pool: &PgPool) -> Result<Vec<Plan>, sqlx::Error> {
    sqlx::query_as!(
        Plan,
        r#"
        SELECT id, name, price::float8 as "price!", billing_cycle, stripe_price_id, is_active 
        FROM plans 
        ORDER BY price ASC
        "#
    )
    .fetch_all(pool)
    .await
}

pub async fn create_plan(
    pool: &PgPool,
    name: &str,
    price: f64,
    billing_cycle: &str,
    stripe_price_id: Option<&str>,
) -> Result<Uuid, sqlx::Error> {
    let row = sqlx::query!(
        r#"
        INSERT INTO plans (name, price, billing_cycle, stripe_price_id)
        VALUES ($1, $2::float8, $3, $4)
        RETURNING id
        "#,
        name, price, billing_cycle, stripe_price_id
    )
    .fetch_one(pool)
    .await?;
    Ok(row.id)
}

pub async fn toggle_plan(pool: &PgPool, plan_id: Uuid, is_active: bool) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"UPDATE plans SET is_active = $1 WHERE id = $2"#,
        is_active, plan_id
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn update_plan(
    pool: &PgPool,
    plan_id: Uuid,
    name: &str,
    price: f64,
    billing_cycle: &str,
    stripe_price_id: Option<&str>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        r#"
        UPDATE plans
        SET name = $1, price = $2, billing_cycle = $3, stripe_price_id = $4
        WHERE id = $5
        "#,
    )
    .bind(name)
    .bind(price)
    .bind(billing_cycle)
    .bind(stripe_price_id)
    .bind(plan_id)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}

pub enum DeletePlanResult {
    Deleted,
    NotFound,
    InUse,
}

pub async fn delete_plan(pool: &PgPool, plan_id: Uuid) -> Result<DeletePlanResult, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let plan = sqlx::query_scalar::<_, Uuid>("SELECT id FROM plans WHERE id = $1 FOR UPDATE")
        .bind(plan_id)
        .fetch_optional(&mut *tx)
        .await?;

    if plan.is_none() {
        tx.rollback().await?;
        return Ok(DeletePlanResult::NotFound);
    }

    let is_in_use = sqlx::query_scalar::<_, bool>(
        r#"
        SELECT EXISTS (SELECT 1 FROM subscriptions WHERE plan_id = $1)
            OR EXISTS (SELECT 1 FROM payments WHERE plan_id = $1)
        "#,
    )
    .bind(plan_id)
    .fetch_one(&mut *tx)
    .await?;

    if is_in_use {
        tx.rollback().await?;
        return Ok(DeletePlanResult::InUse);
    }

    sqlx::query("DELETE FROM plans WHERE id = $1")
        .bind(plan_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(DeletePlanResult::Deleted)
}