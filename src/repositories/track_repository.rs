use sqlx::SqlitePool;

use crate::models::track::Track;

pub async fn find_all(pool: &SqlitePool) -> Result<Vec<Track>, sqlx::Error> {
    sqlx::query_as::<_, Track>(
        r#"
        SELECT
            id,
            title,
            artist,
            album,
            genre,
            duration_seconds,
            file_path,
            created_at
        FROM tracks
        ORDER BY id
        "#,
    )
    .fetch_all(pool)
    .await
}

pub async fn find_by_id(
    pool: &SqlitePool,
    id: i64,
) -> Result<Option<Track>, sqlx::Error> {
    sqlx::query_as::<_, Track>(
        r#"
        SELECT
            id,
            title,
            artist,
            album,
            genre,
            duration_seconds,
            file_path,
            created_at
        FROM tracks
        WHERE id = ?
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
}

pub async fn delete_by_id(
    pool: &SqlitePool,
    id: i64,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"
        DELETE FROM tracks
        WHERE id = ?
        "#,
    )
    .bind(id)
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

pub async fn create(
    pool: &SqlitePool,
    title: &str,
    artist: &str,
    album: Option<&str>,
    genre: Option<&str>,
    duration_seconds: Option<i64>,
    file_path: &str,
) -> Result<i64, sqlx::Error> {
    let result = sqlx::query(
        r#"
        INSERT INTO tracks (
            title,
            artist,
            album,
            genre,
            duration_seconds,
            file_path
        )
        VALUES (?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(title)
    .bind(artist)
    .bind(album)
    .bind(genre)
    .bind(duration_seconds)
    .bind(file_path)
    .execute(pool)
    .await?;

    Ok(result.last_insert_rowid())
}

pub async fn update_by_id(
    pool: &SqlitePool,
    id: i64,
    title: &str,
    artist: &str,
    album: Option<&str>,
    genre: Option<&str>,
    duration_seconds: Option<i64>,
    file_path: &str,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"
        UPDATE tracks
        SET
            title = ?,
            artist = ?,
            album = ?,
            genre = ?,
            duration_seconds = ?,
            file_path = ?
        WHERE id = ?
        "#,
    )
    .bind(title)
    .bind(artist)
    .bind(album)
    .bind(genre)
    .bind(duration_seconds)
    .bind(file_path)
    .bind(id)
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

pub async fn search(
    pool: &SqlitePool,
    query: &str,
) -> Result<Vec<Track>, sqlx::Error> {
    sqlx::query_as::<_, Track>(
        r#"
        SELECT
            id,
            title,
            artist,
            album,
            genre,
            duration_seconds,
            file_path,
            created_at
        FROM tracks
        WHERE
            title LIKE ? OR
            artist LIKE ? OR
            album LIKE ? OR
            genre LIKE ?
        ORDER BY title
        "#,
    )
    .bind(format!("%{}%", query))
    .bind(format!("%{}%", query))
    .bind(format!("%{}%", query))
    .bind(format!("%{}%", query))
    .fetch_all(pool)
    .await
}