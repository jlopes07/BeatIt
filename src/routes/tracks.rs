use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;

use crate::models::create_track_request::CreateTrackRequest;
use crate::models::track_response::TrackResponse;
use crate::models::update_track_request::UpdateTrackRequest;
use crate::services::track_service;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct SearchTracksQuery {
    pub q: String,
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

pub async fn find_by_id(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<TrackResponse>, StatusCode> {
    match track_service::find_by_id(&state.db, id).await {
        Ok(Some(track)) => Ok(Json(TrackResponse::from(track))),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn delete_by_id(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, StatusCode> {
    match track_service::delete_by_id(&state.db, id).await {
        Ok(1) => Ok(StatusCode::NO_CONTENT),
        Ok(0) => Err(StatusCode::NOT_FOUND),
        Ok(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn update_by_id(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(request): Json<UpdateTrackRequest>,
) -> Result<StatusCode, StatusCode> {
    let rows_affected = track_service::update_by_id(
        &state.db,
        id,
        &request.title,
        &request.artist,
        request.album.as_deref(),
        request.genre.as_deref(),
        request.duration_seconds,
        &request.file_path,
    )
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if rows_affected == 0 {
        return Err(StatusCode::NOT_FOUND);
    }

    Ok(StatusCode::NO_CONTENT)
}

pub async fn search(
    State(state): State<AppState>,
    Query(query): Query<SearchTracksQuery>,
) -> Result<Json<Vec<TrackResponse>>, StatusCode> {
    track_service::search(&state.db, &query.q)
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