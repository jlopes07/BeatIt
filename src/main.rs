mod app;
mod config;
mod routes;
mod server;

#[tokio::main]
async fn main() {
    let config = config::Config::new().unwrap();

    server::run(config).await;
}