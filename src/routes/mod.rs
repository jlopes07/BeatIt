use axum::{routing::get, Router};

use crate::state::AppState;

pub mod health;

pub fn create_routes(state: AppState) -> Router {
    Router::new()
        .nest("/api", api_routes(state))
}

fn api_routes(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health::health))
        .with_state(state)
}