use std::env;

#[derive(Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

impl Config {
    pub fn new() -> Result<Self, String> {
        let host = env::var("BEATIT_HOST")
            .unwrap_or_else(|_| "127.0.0.1".to_string());

        let port = env::var("BEATIT_PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse::<u16>()
            .map_err(|_| "BEATIT_PORT deve ser um numero valido".to_string())?;

        Ok(Self { host, port })
    }

    pub fn address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}