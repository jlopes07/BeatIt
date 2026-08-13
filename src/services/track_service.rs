use sqlx::SqlitePool;

use crate::models::track::Track;
use crate::repositories::track_repository;

pub async fn create(
    pool: &SqlitePool,
    title: &str,
    artist: &str,
    album: Option<&str>,
    genre: Option<&str>,
    duration_seconds: Option<i64>,
    file_path: &str,
) -> Result<i64, sqlx::Error> {
    track_repository::create(
        pool,
        title,
        artist,
        album,
        genre,
        duration_seconds,
        file_path,
    )
    .await
}

pub async fn find_all(
    pool: &SqlitePool,
) -> Result<Vec<crate::models::track::Track>, sqlx::Error> {
    track_repository::find_all(pool).await
}

pub async fn find_by_id(
    pool: &SqlitePool,
    id: i64,
) -> Result<Option<crate::models::track::Track>, sqlx::Error> {
    track_repository::find_by_id(pool, id).await
}

pub async fn delete_by_id(
    pool: &SqlitePool,
    id: i64,
) -> Result<u64, sqlx::Error> {
    track_repository::delete_by_id(pool, id).await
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
    track_repository::update_by_id(
        pool,
        id,
        title,
        artist,
        album,
        genre,
        duration_seconds,
        file_path,
    )
    .await
}

pub async fn search(
    pool: &SqlitePool,
    query: &str,
) -> Result<Vec<Track>, sqlx::Error> {
    track_repository::search(pool, query).await
}