pub mod auth;
pub mod lapangan;
pub mod pemesanan;
pub mod perlengkapan;
pub mod transaksi;

pub fn router() -> axum::Router {
    axum::Router::<crate::state::AppState>::new().with_state(crate::state::AppState)
}
