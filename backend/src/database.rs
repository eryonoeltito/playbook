use sqlx::{PgPool, postgres::PgPoolOptions};

pub async fn buat_pool(database_url: &str) -> Result<PgPool, String> {
    PgPoolOptions::new()
        .connect(database_url)
        .await
        .map_err(|_| {
            "gagal terhubung ke PostgreSQL; periksa DATABASE_URL dan pastikan PostgreSQL dapat dijangkau"
                .to_owned()
        })
}
