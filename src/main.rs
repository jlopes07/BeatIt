mod app;
mod config;
mod database;
mod routes;
mod server;
mod state;

#[tokio::main]
async fn main() {
    let config = config::Config::new().unwrap();

    let db = database::create_pool("sqlite://beatit.db")
        .await
        .expect("Nao foi possivel conectar ao banco de dados");

    let state = state::AppState {
        config: config.clone(),
        db,
    };

    server::run(config, state).await;
}