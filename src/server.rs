use tokio::net::TcpListener;

use crate::app;
use crate::config::Config;
use crate::state::AppState;

pub async fn run(config: Config, state: AppState) {
    let address = config.address();
    let app = app::create_app(state);

    let listener = TcpListener::bind(&address)
        .await
        .expect("Nao foi possivel iniciar o servidor");

    println!("BeatIt server running at http://{}", address);

    axum::serve(listener, app)
        .await
        .expect("O servidor encontrou um erro inesperado");
}