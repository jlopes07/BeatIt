use tokio::net::TcpListener;

mod app;
mod config;
mod routes;

#[tokio::main]
async fn main() {
    let config = config::Config::new().unwrap();
    let app = app::create_app();

    let address = config.address();

    let listener = TcpListener::bind(&address)
        .await
        .unwrap();

    println!("BeatIt server running at http://{}", address);

    axum::serve(listener, app)
        .await
        .unwrap();
}