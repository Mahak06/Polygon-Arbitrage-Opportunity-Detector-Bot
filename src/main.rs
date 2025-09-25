// use anyhow::Result;
// use dotenv::dotenv;
// use tokio::time::{interval, Duration};
// use tracing::{info, error, warn};
// use tracing_subscriber;  

// // Declare all modules
// pub mod config;
// pub mod database;
// pub mod dex;
// pub mod arbitrage;
// pub mod price_fetcher;
// pub mod types;

// // Import the types we'll actually use
// use crate::config::Config;
// use crate::database::Database;
// use crate::arbitrage::ArbitrageEngine;

// #[tokio::main]
// async fn main() -> Result<()> {
//     // Initialize environment and logging
//     dotenv().ok();
//     tracing_subscriber::fmt::init();  // Use this instead of just init()
    
//     info!("Starting Polygon Arbitrage Bot");
    
//     // Load configuration
//     let config = match Config::from_env() {
//         Ok(config) => {
//             info!("Configuration loaded successfully");
//             config
//         }
//         Err(e) => {
//             error!("Failed to load configuration: {}", e);
//             return Err(e);
//         }
//     };
    
//     // Initialize database connection
//     info!("Connecting to database...");
//     let database = Database::connect(&config.database_url).await?;
//     info!("Database connection established");
    
//     // Run database migrations
//     database.migrate().await?;
//     info!("Database migrations completed");
    
//     // Initialize arbitrage engine
//     info!("Initializing arbitrage engine...");
//     let mut engine = ArbitrageEngine::new(config.clone(), database).await?;
//     info!("Arbitrage engine initialized");
    
//     // Start main monitoring loop
//     let mut check_interval = interval(Duration::from_millis(config.check_interval_ms));
//     info!("Starting arbitrage monitoring loop (checking every {}ms)", config.check_interval_ms);
    
//     loop {
//         check_interval.tick().await;
        
//         match engine.check_arbitrage_opportunities().await {
//             Ok(opportunities) => {
//                 if !opportunities.is_empty() {
//                     info!("Found {} arbitrage opportunities", opportunities.len());
//                     for (i, opportunity) in opportunities.iter().enumerate() {
//                         info!("Opportunity {}: {}", i + 1, opportunity);
//                     }
//                 } else {
//                     info!("No profitable arbitrage opportunities found");
//                 }
//             }
//             Err(e) => {
//                 error!("Error checking arbitrage opportunities: {}", e);
//                 // Continue running despite errors
//                 warn!("Continuing to monitor...");
//             }
//         }
//     }
// }


// Updated main.rs - Add database statistics reporting
use anyhow::Result;
use dotenv::dotenv;
use tokio::time::{interval, Duration};
use tracing::{info, error, warn};
use tracing_subscriber;

// Declare all modules
pub mod config;
pub mod database;
pub mod dex;
pub mod arbitrage;
pub mod price_fetcher;
pub mod types;

// Import the types we'll actually use
use crate::config::Config;
use crate::database::Database;
use crate::arbitrage::ArbitrageEngine;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize environment and logging
    dotenv().ok();
    tracing_subscriber::fmt::init();
    info!("🚀 Starting Polygon Arbitrage Bot with Database Storage");

    // Load configuration
    let config = match Config::from_env() {
        Ok(config) => {
            info!("✅ Configuration loaded successfully");
            config
        }
        Err(e) => {
            error!("❌ Failed to load configuration: {}", e);
            return Err(e);
        }
    };

    // Initialize database connection
    info!("🔗 Connecting to database...");
    let database = Database::connect(&config.database_url).await?;
    info!("✅ Database connection established");

    // Run database migrations
    database.migrate().await?;
    info!("✅ Database migrations completed");

    // Show initial database statistics
    database.get_database_stats().await?;

    // Initialize arbitrage engine
    info!("🔧 Initializing arbitrage engine...");
    let mut engine = ArbitrageEngine::new(config.clone(), database).await?;
    info!("✅ Arbitrage engine initialized");

    // Start main monitoring loop
    let mut check_interval = interval(Duration::from_millis(config.check_interval_ms));
    let mut stats_interval = interval(Duration::from_secs(300)); // Show stats every 5 minutes

    info!("🔍 Starting arbitrage monitoring loop (checking every {}ms)", config.check_interval_ms);

    loop {
        tokio::select! {
            _ = check_interval.tick() => {
                match engine.check_arbitrage_opportunities().await {
                    Ok(opportunities) => {
                        if !opportunities.is_empty() {
                            info!("🎯 Found {} arbitrage opportunities", opportunities.len());
                            for (i, opportunity) in opportunities.iter().enumerate() {
                                info!("Opportunity {}: {}", i + 1, opportunity);
                            }
                        } else {
                            info!("ℹ️ No profitable arbitrage opportunities found");
                        }
                    }
                    Err(e) => {
                        error!("❌ Error checking arbitrage opportunities: {}", e);
                        warn!("⚠️ Continuing to monitor...");
                    }
                }
            }
            _ = stats_interval.tick() => {
                info!("📊 Displaying periodic database statistics...");
                if let Err(e) = engine.get_database_stats().await {
                    error!("Failed to get database stats: {}", e);
                }
            }
        }
    }
}