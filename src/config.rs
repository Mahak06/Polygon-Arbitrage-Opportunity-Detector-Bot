use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    pub polygon_rpc_url: String,
    pub database_url: String,
    pub min_profit_threshold: f64,
    pub trade_size_usdc: f64,
    pub check_interval_ms: u64,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        // Load .env file explicitly
        if let Err(e) = dotenv::dotenv() {
            println!("Warning: Could not load .env file: {}", e);
        }
        
        Ok(Config {
            polygon_rpc_url: env::var("POLYGON_RPC_URL")
                .unwrap_or_else(|_| "https://polygon-rpc.com/".to_string()),
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| {
                    println!("DATABASE_URL not found, using default");
                    "postgresql://postgres:Mahak@1234@localhost:5432/arbitrage_bot".to_string()
                }),
            min_profit_threshold: env::var("MIN_PROFIT_THRESHOLD")
                .unwrap_or_else(|_| "10.0".to_string())
                .parse()
                .map_err(|e| anyhow!("Invalid MIN_PROFIT_THRESHOLD: {}", e))?,
            trade_size_usdc: env::var("TRADE_SIZE_USDC")
                .unwrap_or_else(|_| "1000.0".to_string())
                .parse()
                .map_err(|e| anyhow!("Invalid TRADE_SIZE_USDC: {}", e))?,
            check_interval_ms: env::var("CHECK_INTERVAL_MS")
                .unwrap_or_else(|_| "5000".to_string())
                .parse()
                .map_err(|e| anyhow!("Invalid CHECK_INTERVAL_MS: {}", e))?,
        })
    }
}
