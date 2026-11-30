mod controllers;
mod middleware;
mod models;
mod routes;
mod services;
mod state;
mod views;

#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:4000")
        .await
        .expect("gagal membuka listener backend pada 127.0.0.1:4000");

    axum::serve(listener, routes::router())
        .await
        .expect("server backend berhenti dengan kesalahan");
}
