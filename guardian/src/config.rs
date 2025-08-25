use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub solana_rpc_url: String,
    pub guardian_keypair_path: String,
    pub coprocessor_url: String,
    pub monero_rpc_url: String,
    pub monero_username: String,
    pub monero_password: String,
    pub poll_interval_ms: u64,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            solana_rpc_url: env::var("SOLANA_RPC_URL").unwrap_or_else(|_| "https://api.devnet.solana.com".to_string()),
            guardian_keypair_path: env::var("GUARDIAN_KEYPAIR_PATH").unwrap_or_else(|_| "~/.config/solana/id.json".to_string()),
            coprocessor_url: env::var("COPROCESSOR_URL").unwrap_or_else(|_| "http://localhost:8080".to_string()),
            monero_rpc_url: env::var("MONERO_RPC_URL").unwrap_or_else(|_| "http://localhost:18083".to_string()),
            monero_username: env::var("MONERO_USERNAME").unwrap_or_else(|_| "monero".to_string()),
            monero_password: env::var("MONERO_PASSWORD").unwrap_or_else(|_| "monero".to_string()),
            poll_interval_ms: env::var("POLL_INTERVAL_MS").unwrap_or_else(|_| "5000".to_string()).parse()?,
        })
    }
}