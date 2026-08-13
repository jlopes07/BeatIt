mod app;
mod config;
mod database;
mod models;
mod repositories;
mod routes;
mod server;
mod services;
mod state;

#[tokio::main]
async fn main() {
    let config = config::Config::new().unwrap();

    let db = database::create_pool("sqlite://beatit.db")
        .await
        .expect("Nao foi possivel conectar ao banco de dados");

    database::check_connection(&db)
        .await
        .expect("Nao foi possivel verificar a conexao com o banco de dados");

    let state = state::AppState {
        config: config.clone(),
        db,
    };

    server::run(config, state).await;
}