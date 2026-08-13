use axum::{routing::{get, post}, Router};

use crate::state::AppState;

pub mod health;
pub mod tracks;

pub fn create_routes(state: AppState) -> Router {
    Router::new()
        .nest("/api", api_routes(state))
}

fn api_routes(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health::health))
        .route(
            "/tracks",
            post(tracks::create_track).get(tracks::find_all),
        )
        .route("/tracks/search", get(tracks::search))
        .route(
            "/tracks/{id}",
            get(tracks::find_by_id)
                .delete(tracks::delete_by_id)
                .put(tracks::update_by_id),
        )
        .with_state(state)
}