use crate::db::models::AppSettings;
use sqlx::PgPool;

pub async fn get_settings(pool: &PgPool) -> Result<AppSettings, sqlx::Error> {
    sqlx::query_as::<_, AppSettings>(
        r#"
        SELECT 
            app_name, tagline, support_email, support_phone, 
            contact_email, logo_url, favicon_url, trial_length_days, 
            stripe_enabled, mpesa_enabled, default_currency, usd_to_kes::float8 AS usd_to_kes
        FROM app_settings WHERE id = 1
        "#,
    )
    .fetch_one(pool)
    .await
}

pub async fn update_settings(
    pool: &PgPool,
    app_name: &str,
    tagline: &str,
    support_email: &str,
    support_phone: Option<&str>,
    contact_email: &str,
    trial_days: i32,
    stripe_enabled: bool,
    mpesa_enabled: bool,
    default_currency: &str,
    usd_to_kes: f64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        UPDATE app_settings 
        SET 
            app_name = $1, tagline = $2, support_email = $3, 
            support_phone = $4, contact_email = $5, trial_length_days = $6, 
            stripe_enabled = $7, mpesa_enabled = $8, default_currency = $9,
            usd_to_kes = $10, updated_at = NOW()
        WHERE id = 1
        "#,
    )
    .bind(app_name)
    .bind(tagline)
    .bind(support_email)
    .bind(support_phone)
    .bind(contact_email)
    .bind(trial_days)
    .bind(stripe_enabled)
    .bind(mpesa_enabled)
    .bind(default_currency)
    .bind(usd_to_kes)
    .execute(pool)
    .await?;
    Ok(())
}
