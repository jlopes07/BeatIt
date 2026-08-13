use axum::{routing::get, Router};

pub mod health;

pub fn create_routes() -> Router {
    Router::new()
        .nest("/api", api_routes())
}

fn api_routes() -> Router {
    Router::new()
        .route("/health", get(health::health))
}