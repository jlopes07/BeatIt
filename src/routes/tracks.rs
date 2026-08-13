use axum::{extract::State, http::StatusCode, Json};
use serde::Deserialize;

use crate::services::track_service;
use crate::state::AppState;

#[derive(Deserialize)]
pub struct CreateTrackRequest {
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub genre: Option<String>,
    pub duration_seconds: Option<i64>,
    pub file_path: String,
}

pub async fn create_track(
    State(state): State<AppState>,
    Json(request): Json<CreateTrackRequest>,
) -> Result<StatusCode, StatusCode> {
    track_service::create(
        &state.db,
        &request.title,
        &request.artist,
        request.album.as_deref(),
        request.genre.as_deref(),
        request.duration_seconds,
        &request.file_path,
    )
    .await
    .map(|_| StatusCode::CREATED)
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

pub async fn find_all(
    State(state): State<AppState>,
) -> Result<Json<Vec<crate::models::track::Track>>, StatusCode> {
    track_service::find_all(&state.db)
        .await
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}