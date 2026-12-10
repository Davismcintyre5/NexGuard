use sqlx::PgPool;
use uuid::Uuid;

pub async fn get_all(pool: &PgPool) -> Result<Vec<serde_json::Value>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"SELECT id, name, platform as "type", version, arch, link, size, min_os as "minOS", release_notes as "releaseNotes", is_enabled as "enabled" FROM downloads ORDER BY created_at DESC"#
    )
    .fetch_all(pool)
    .await?;

    Ok(rows.into_iter().map(|r| serde_json::json!({
        "id": r.id, "name": r.name, "type": r.r#type, "version": r.version,
        "arch": r.arch, "link": r.link, "size": r.size, "minOS": r.minOS,
        "releaseNotes": r.releaseNotes, "enabled": r.enabled
    })).collect())
}

pub async fn create(pool: &PgPool, name: &str, ptype: &str, version: &str, arch: &str, link: &str, size: &str, min_os: &str, notes: &str, enabled: bool) -> Result<Uuid, sqlx::Error> {
    let row = sqlx::query!(
        r#"INSERT INTO downloads (name, platform, version, arch, link, size, min_os, release_notes, is_enabled) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING id"#,
        name, ptype, version, arch, link, size, min_os, notes, enabled
    ).fetch_one(pool).await?;
    Ok(row.id)
}

pub async fn update(pool: &PgPool, id: Uuid, name: &str, ptype: &str, version: &str, arch: &str, link: &str, size: &str, min_os: &str, notes: &str, enabled: bool) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"UPDATE downloads SET name = $1, platform = $2, version = $3, arch = $4, link = $5, size = $6, min_os = $7, release_notes = $8, is_enabled = $9 WHERE id = $10"#,
        name, ptype, version, arch, link, size, min_os, notes, enabled, id
    ).execute(pool).await?;
    Ok(())
}

pub async fn toggle(pool: &PgPool, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query!(r#"UPDATE downloads SET is_enabled = NOT is_enabled WHERE id = $1"#, id).execute(pool).await?;
    Ok(())
}

pub async fn delete(pool: &PgPool, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query!(r#"DELETE FROM downloads WHERE id = $1"#, id).execute(pool).await?;
    Ok(())
}