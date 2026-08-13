use axum::{routing::get, Router};

mod routes;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/api/health", get(routes::health::health));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("BeatIt server running at http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .unwrap();
}