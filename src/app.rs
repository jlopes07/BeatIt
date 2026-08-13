use axum::Router;

use crate::routes;

pub fn create_app() -> Router {
    routes::create_routes()
}