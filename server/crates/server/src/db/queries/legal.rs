use sqlx::PgPool;
use uuid::Uuid;
use crate::db::models::LegalDocument;

pub async fn list_legal(pool: &PgPool) -> Result<Vec<LegalDocument>, sqlx::Error> {
    sqlx::query_as!(
        LegalDocument,
        r#"SELECT id, slug, title, content, version, is_published, updated_at FROM legal_documents ORDER BY updated_at DESC"#
    )
    .fetch_all(pool)
    .await
}

pub async fn upsert_legal(
    pool: &PgPool,
    slug: &str,
    title: &str,
    content: &str,
    version: &str,
    is_published: bool,
) -> Result<Uuid, sqlx::Error> {
    let row = sqlx::query!(
        r#"
        INSERT INTO legal_documents (slug, title, content, version, is_published)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (slug) DO UPDATE 
        SET title = EXCLUDED.title, 
            content = EXCLUDED.content, 
            version = EXCLUDED.version, 
            is_published = EXCLUDED.is_published,
            updated_at = NOW()
        RETURNING id
        "#,
        slug, title, content, version, is_published
    )
    .fetch_one(pool)
    .await?;
    Ok(row.id)
}