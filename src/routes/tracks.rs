use axum::{extract::State, http::StatusCode, Json};

use crate::models::create_track_request::CreateTrackRequest;
use crate::models::track_response::TrackResponse;
use crate::services::track_service;
use crate::state::AppState;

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
) -> Result<Json<Vec<TrackResponse>>, StatusCode> {
    track_service::find_all(&state.db)
        .await
        .map(|tracks| {
            Json(
                tracks
                    .into_iter()
                    .map(TrackResponse::from)
                    .collect(),
            )
        })
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}