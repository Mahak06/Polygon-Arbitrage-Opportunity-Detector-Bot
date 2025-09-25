//! Polygon Arbitrage Bot Library

pub mod config;
pub mod database;
pub mod dex;
pub mod arbitrage;
pub mod price_fetcher;
pub mod types;

// Re-export main types for easier access
pub use config::Config;
pub use database::Database;
pub use arbitrage::ArbitrageEngine;
pub use price_fetcher::PriceFetcher;
pub use types::ArbitrageOpportunity;
