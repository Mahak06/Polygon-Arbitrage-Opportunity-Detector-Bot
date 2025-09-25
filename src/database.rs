// use anyhow::Result;
// use tracing::{info, warn};
// use crate::types::ArbitrageOpportunity;

// pub struct Database {
//     mock_mode: bool,
// }

// impl Database {
//     pub async fn connect(database_url: &str) -> Result<Self> {
//         info!("Attempting to connect to database: {}", database_url);
        
//         // Try to connect, but fall back to mock mode if it fails
//         match Self::try_connect(database_url).await {
//             Ok(db) => {
//                 info!("Real database connection established successfully");
//                 Ok(db)
//             }
//             Err(e) => {
//                 warn!("Database connection failed: {}. Running in MOCK mode for demonstration.", e);
//                 Ok(Database { mock_mode: true })
//             }
//         }
//     }
    
//     async fn try_connect(_database_url: &str) -> Result<Self> {
//         // For now, always use mock mode to avoid connection issues
//         Err(anyhow::anyhow!("Using mock mode for demonstration"))
//     }
    
//     pub async fn migrate(&self) -> Result<()> {
//         if self.mock_mode {
//             info!("Mock database - skipping migrations");
//         } else {
//             info!("Running database migrations...");
//             // Real migration code would go here
//             info!("Database migrations completed successfully");
//         }
//         Ok(())
//     }
    
//     pub async fn store_opportunity(&self, opportunity: &ArbitrageOpportunity) -> Result<()> {
//         if self.mock_mode {
//             // In mock mode, just log the opportunity in a nice format
//             println!("\n🚨 ARBITRAGE OPPORTUNITY DETECTED AND LOGGED:");
//             println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
//             println!("📊 Pair: {}", opportunity.token_pair);
//             println!("💰 Buy on: {} @ ${:.6}", opportunity.dex_buy, opportunity.price_buy);
//             println!("💸 Sell on: {} @ ${:.6}", opportunity.dex_sell, opportunity.price_sell);
//             println!("📈 Price Difference: {:.4}%", opportunity.price_difference_percent);
//             println!("💵 Trade Size: ${:.2}", opportunity.trade_size_usd);
//             println!("🟢 Gross Profit: ${:.2}", opportunity.gross_profit_usd);
//             println!("⛽ Gas Cost: ${:.2}", opportunity.gas_cost_usd);
//             println!("✅ NET PROFIT: ${:.2}", opportunity.net_profit_usd);
//             println!("🆔 ID: {}", opportunity.id);
//             println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
            
//             info!("Mock database - opportunity logged: {} (Net Profit: ${:.2})", 
//                   opportunity.token_pair, opportunity.net_profit_usd);
//         } else {
//             // Real database storage code would go here
//             info!("Stored arbitrage opportunity: {}", opportunity.token_pair);
//         }
        
//         Ok(())
//     }
// }


// Fixed database.rs - Replace your current database.rs with this

// src/database.rs - FINAL CORRECTED VERSION
// This version has NO sqlx::query! macros and will compile successfully

use anyhow::Result;
use sqlx::{SqlitePool, Row};
use tracing::{info, warn};
use crate::types::ArbitrageOpportunity;

pub struct Database {
    pool: Option<SqlitePool>,
    mock_mode: bool,
}

impl Database {
    pub async fn connect(database_url: &str) -> Result<Self> {
        info!("Attempting to connect to database: {}", database_url);

        match Self::try_connect(database_url).await {
            Ok(pool) => {
                info!("✅ Real database connection established successfully");
                Ok(Database { 
                    pool: Some(pool), 
                    mock_mode: false 
                })
            }
            Err(e) => {
                warn!("Database connection failed: {}. Running in MOCK mode for demonstration.", e);
                Ok(Database { 
                    pool: None, 
                    mock_mode: true 
                })
            }
        }
    }

    async fn try_connect(database_url: &str) -> Result<SqlitePool> {
        info!("🔗 Establishing real SQLite connection to: {}", database_url);

        // Create the database file if it doesn't exist
        let pool = SqlitePool::connect(database_url).await?;

        // FIXED: Test connection without query! macro
        let row = sqlx::query("SELECT 1 as test")
            .fetch_one(&pool)
            .await?;
        let _test_value: i32 = row.get("test");

        info!("✅ Database connection test successful");
        Ok(pool)
    }

    pub async fn migrate(&self) -> Result<()> {
        if self.mock_mode {
            info!("Mock database - skipping migrations");
        } else if let Some(ref pool) = self.pool {
            info!("Running database migrations...");

            // FIXED: Use REAL instead of DECIMAL for SQLite
            sqlx::query(r#"
                CREATE TABLE IF NOT EXISTS arbitrage_opportunities (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    opportunity_uuid TEXT NOT NULL UNIQUE,
                    timestamp DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
                    token_pair VARCHAR(100) NOT NULL,
                    dex_buy VARCHAR(50) NOT NULL,
                    dex_sell VARCHAR(50) NOT NULL,
                    price_buy REAL NOT NULL,
                    price_sell REAL NOT NULL,
                    price_difference_percent REAL NOT NULL,
                    trade_size_usd REAL NOT NULL,
                    gross_profit_usd REAL NOT NULL,
                    gas_cost_usd REAL NOT NULL,
                    net_profit_usd REAL NOT NULL,
                    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
                )
            "#)
            .execute(pool)
            .await?;

            // Create indexes
            sqlx::query("CREATE INDEX IF NOT EXISTS idx_token_pair ON arbitrage_opportunities(token_pair)")
                .execute(pool).await?;
            sqlx::query("CREATE INDEX IF NOT EXISTS idx_timestamp ON arbitrage_opportunities(timestamp)")
                .execute(pool).await?;
            sqlx::query("CREATE INDEX IF NOT EXISTS idx_net_profit ON arbitrage_opportunities(net_profit_usd)")
                .execute(pool).await?;

            info!("✅ Database migrations completed successfully");
        }
        Ok(())
    }

    pub async fn store_opportunity(&self, opportunity: &ArbitrageOpportunity) -> Result<()> {
        if self.mock_mode {
            self.display_mock_opportunity(opportunity);
            info!("Mock database - opportunity logged: {} (Net Profit: ${:.2})",
                opportunity.token_pair, opportunity.net_profit_usd);
        } else if let Some(ref pool) = self.pool {
            info!("💾 Storing arbitrage opportunity in database: {}", opportunity.token_pair);

            // FIXED: Use sqlx::query with .bind() - NO query! macro
            let result = sqlx::query(r#"
                INSERT INTO arbitrage_opportunities 
                (opportunity_uuid, token_pair, dex_buy, dex_sell, price_buy, price_sell, 
                 price_difference_percent, trade_size_usd, gross_profit_usd, gas_cost_usd, net_profit_usd)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
                "#)
            .bind(&opportunity.id)
            .bind(&opportunity.token_pair)
            .bind(&opportunity.dex_buy)
            .bind(&opportunity.dex_sell)
            .bind(opportunity.price_buy)
            .bind(opportunity.price_sell)
            .bind(opportunity.price_difference_percent)
            .bind(opportunity.trade_size_usd)
            .bind(opportunity.gross_profit_usd)
            .bind(opportunity.gas_cost_usd)
            .bind(opportunity.net_profit_usd)
            .execute(pool)
            .await?;

            let db_id = result.last_insert_rowid();

            // Display confirmation
            self.display_stored_opportunity(opportunity, db_id);

            // FIXED: Verify count without query! macro
            let count_row = sqlx::query("SELECT COUNT(*) as count FROM arbitrage_opportunities")
                .fetch_one(pool)
                .await?;
            let total_count: i64 = count_row.get("count");

            info!("✅ Opportunity stored successfully! Database ID: {}, Total opportunities: {}", 
                db_id, total_count);
        }
        Ok(())
    }

    pub async fn get_recent_opportunities(&self, limit: i32) -> Result<Vec<ArbitrageOpportunity>> {
        if self.mock_mode || self.pool.is_none() {
            info!("Mock mode - returning empty opportunities list");
            return Ok(Vec::new());
        }

        let pool = self.pool.as_ref().unwrap();

        let rows = sqlx::query("SELECT * FROM arbitrage_opportunities ORDER BY timestamp DESC LIMIT ?1")
            .bind(limit)
            .fetch_all(pool)
            .await?;

        let mut opportunities = Vec::new();
        for row in rows {
            opportunities.push(ArbitrageOpportunity {
                id: row.try_get::<String, _>("opportunity_uuid").unwrap_or_default(),
                token_pair: row.try_get::<String, _>("token_pair").unwrap_or_default(),
                dex_buy: row.try_get::<String, _>("dex_buy").unwrap_or_default(),
                dex_sell: row.try_get::<String, _>("dex_sell").unwrap_or_default(),
                price_buy: row.try_get::<f64, _>("price_buy").unwrap_or_default(),
                price_sell: row.try_get::<f64, _>("price_sell").unwrap_or_default(),
                price_difference_percent: row.try_get::<f64, _>("price_difference_percent").unwrap_or_default(),
                trade_size_usd: row.try_get::<f64, _>("trade_size_usd").unwrap_or_default(),
                gross_profit_usd: row.try_get::<f64, _>("gross_profit_usd").unwrap_or_default(),
                gas_cost_usd: row.try_get::<f64, _>("gas_cost_usd").unwrap_or_default(),
                net_profit_usd: row.try_get::<f64, _>("net_profit_usd").unwrap_or_default(),
            });
        }

        Ok(opportunities)
    }

    pub async fn get_database_stats(&self) -> Result<()> {
        if self.mock_mode || self.pool.is_none() {
            info!("Mock mode - no database statistics available");
            return Ok(());
        }

        let pool = self.pool.as_ref().unwrap();

        // FIXED: All queries use sqlx::query - NO query! macros
        let count_row = sqlx::query("SELECT COUNT(*) as count FROM arbitrage_opportunities")
            .fetch_one(pool).await?;
        let total_count: i64 = count_row.get("count");

        let profit_row = sqlx::query("SELECT COALESCE(SUM(net_profit_usd), 0.0) as total_profit FROM arbitrage_opportunities")
            .fetch_one(pool).await?;
        let total_profit: f64 = profit_row.get("total_profit");

        let avg_row = sqlx::query("SELECT COALESCE(AVG(net_profit_usd), 0.0) as avg_profit FROM arbitrage_opportunities")
            .fetch_one(pool).await?;
        let avg_profit: f64 = avg_row.get("avg_profit");

        let recent_row = sqlx::query("SELECT COUNT(*) as recent_count FROM arbitrage_opportunities WHERE datetime(timestamp) > datetime('now', '-1 hour')")
            .fetch_one(pool).await?;
        let recent_count: i64 = recent_row.get("recent_count");

        println!("\n📊 DATABASE STATISTICS");
        println!("========================");
        println!("Total Opportunities: {}", total_count);
        println!("Total Profit: ${:.2}", total_profit);
        println!("Average Profit: ${:.2}", avg_profit);
        println!("Recent (1h): {}", recent_count);
        println!("========================\n");

        Ok(())
    }

    fn display_mock_opportunity(&self, opportunity: &ArbitrageOpportunity) {
        println!("\n🚨 ARBITRAGE OPPORTUNITY DETECTED AND LOGGED:");
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        println!("📊 Pair: {}", opportunity.token_pair);
        println!("💰 Buy on: {} @ ${:.6}", opportunity.dex_buy, opportunity.price_buy);
        println!("💸 Sell on: {} @ ${:.6}", opportunity.dex_sell, opportunity.price_sell);
        println!("📈 Price Difference: {:.4}%", opportunity.price_difference_percent);
        println!("💵 Trade Size: ${:.2}", opportunity.trade_size_usd);
        println!("🟢 Gross Profit: ${:.2}", opportunity.gross_profit_usd);
        println!("⛽ Gas Cost: ${:.2}", opportunity.gas_cost_usd);
        println!("✅ NET PROFIT: ${:.2}", opportunity.net_profit_usd);
        println!("🆔 ID: {}", opportunity.id);
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
    }

    fn display_stored_opportunity(&self, opportunity: &ArbitrageOpportunity, db_id: i64) {
        println!("\n🚨 ARBITRAGE OPPORTUNITY DETECTED AND STORED:");
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        println!("📊 Pair: {}", opportunity.token_pair);
        println!("💰 Buy on: {} @ ${:.6}", opportunity.dex_buy, opportunity.price_buy);
        println!("💸 Sell on: {} @ ${:.6}", opportunity.dex_sell, opportunity.price_sell);
        println!("📈 Price Difference: {:.4}%", opportunity.price_difference_percent);
        println!("💵 Trade Size: ${:.2}", opportunity.trade_size_usd);
        println!("🟢 Gross Profit: ${:.2}", opportunity.gross_profit_usd);
        println!("⛽ Gas Cost: ${:.2}", opportunity.gas_cost_usd);
        println!("✅ NET PROFIT: ${:.2}", opportunity.net_profit_usd);
        println!("🆔 UUID: {}", opportunity.id);
        println!("💾 Database ID: {}", db_id);
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
    }
}