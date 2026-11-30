pub mod auth;
pub mod lapangan;
pub mod pemesanan;
pub mod perlengkapan;
pub mod transaksi;

pub fn router(state: crate::state::AppState) -> axum::Router {
    axum::Router::new().with_state(state)
}
