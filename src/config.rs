#[derive(Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let host =
            std::env::var("TELNET_HOST").map_err(|_| "TELNET_HOST is not set".to_string())?;

        let port = match std::env::var("TELNET_PORT") {
            Ok(p) => p.parse().map_err(|_| format!("invalid TELNET_PORT: {p}"))?,
            Err(_) => 992, // default
        };

        Ok(Self { host, port })
    }
}
