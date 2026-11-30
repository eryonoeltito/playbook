mod config;
mod controllers;
mod database;
mod middleware;
mod models;
mod routes;
mod services;
mod state;
mod views;

#[tokio::main]
async fn main() {
    let konfigurasi = config::Config::baca_dari_env()
        .unwrap_or_else(|kesalahan| panic!("konfigurasi aplikasi tidak valid: {kesalahan}"));

    let pool = database::buat_pool(&konfigurasi.database_url)
        .await
        .unwrap_or_else(|kesalahan| panic!("{kesalahan}"));

    let state = state::AppState { pool };

    let listener =
        tokio::net::TcpListener::bind((konfigurasi.server_host.as_str(), konfigurasi.server_port))
            .await
            .unwrap_or_else(|_| panic!("gagal membuka listener backend pada konfigurasi server"));

    axum::serve(listener, routes::router(state))
        .await
        .expect("server backend berhenti dengan kesalahan");
}
