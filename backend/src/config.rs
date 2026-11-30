use std::io::ErrorKind;

pub struct Config {
    pub server_host: String,
    pub server_port: u16,
    pub database_url: String,
}

impl Config {
    pub fn baca_dari_env() -> Result<Self, String> {
        match dotenvy::dotenv() {
            Ok(_) => {}
            Err(dotenvy::Error::Io(kesalahan)) if kesalahan.kind() == ErrorKind::NotFound => {}
            Err(_) => return Err("gagal memuat konfigurasi dari file .env".to_owned()),
        }

        let server_host = std::env::var("SERVER_HOST")
            .map_err(|_| "variabel SERVER_HOST belum diatur".to_owned())?;
        if server_host.trim().is_empty() {
            return Err("variabel SERVER_HOST tidak boleh kosong".to_owned());
        }

        let server_port = std::env::var("SERVER_PORT")
            .map_err(|_| "variabel SERVER_PORT belum diatur".to_owned())?
            .parse::<u16>()
            .map_err(|_| "variabel SERVER_PORT harus berupa angka port yang valid".to_owned())?;

        let database_url = std::env::var("DATABASE_URL")
            .map_err(|_| "variabel DATABASE_URL belum diatur".to_owned())?;
        if database_url.trim().is_empty() {
            return Err("variabel DATABASE_URL tidak boleh kosong".to_owned());
        }

        Ok(Self {
            server_host,
            server_port,
            database_url,
        })
    }
}
