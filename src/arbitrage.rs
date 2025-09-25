use anyhow::Result;
use tracing::{info, warn, error};
use crate::config::Config;
use crate::database::Database;
use crate::types::ArbitrageOpportunity;
use crate::price_fetcher::PriceFetcher;

pub struct ArbitrageEngine {
    pub config: Config,
    database: Database,
    price_fetcher: PriceFetcher,
}

impl ArbitrageEngine {
    pub async fn new(config: Config, database: Database) -> Result<Self> {
        info!("Initializing ArbitrageEngine with real DEX integration");
        
        let price_fetcher = PriceFetcher::new(&config.polygon_rpc_url).await?;
        
        Ok(Self {
            config,
            database,
            price_fetcher,
        })
    }
    
    pub async fn check_arbitrage_opportunities(&mut self) -> Result<Vec<String>> {
        info!("Scanning for real arbitrage opportunities on Polygon");
        
        let mut opportunity_descriptions = Vec::new();
        
        // Monitor major trading pairs
        let pairs = vec![
            "WETH/USDC",
            "WBTC/USDC",
        ];
        
        for pair in pairs {
            match self.analyze_pair_with_real_data(pair).await {
                Ok(Some(opportunity)) => {
                    info!("🚨 ARBITRAGE OPPORTUNITY DETECTED: {}", opportunity);
                    
                    // Store in database
                    if let Err(e) = self.database.store_opportunity(&opportunity).await {
                        error!("Failed to store opportunity: {}", e);
                    } else {
                        info!("✅ Opportunity stored in database");
                    }
                    
                    opportunity_descriptions.push(opportunity.to_string());
                }
                Ok(None) => {
                    info!("No profitable opportunity found for {}", pair);
                }
                Err(e) => {
                    error!("Error analyzing pair {}: {}", pair, e);
                    // Continue with other pairs
                }
            }
        }
        
        if opportunity_descriptions.is_empty() {
            info!("No arbitrage opportunities found in this cycle");
        } else {
            info!("Found {} profitable opportunities!", opportunity_descriptions.len());
        }
        
        Ok(opportunity_descriptions)
    }
    
    async fn analyze_pair_with_real_data(&self, pair: &str) -> Result<Option<ArbitrageOpportunity>> {
        info!("Fetching real prices for {} from Polygon DEXes", pair);
        
        // Fetch real prices from both DEXes
        let uniswap_price = match self.price_fetcher.get_price(pair, "uniswap").await {
            Ok(price) => price,
            Err(e) => {
                warn!("Failed to get Uniswap price for {}: {}", pair, e);
                return Ok(None);
            }
        };
        
        let quickswap_price = match self.price_fetcher.get_price(pair, "quickswap").await {
            Ok(price) => price,
            Err(e) => {
                warn!("Failed to get QuickSwap price for {}: {}", pair, e);
                return Ok(None);
            }
        };
        
        info!("Real prices fetched - {}: Uniswap=${:.6}, QuickSwap=${:.6}", 
              pair, uniswap_price, quickswap_price);
        
        // Determine arbitrage direction
        let (buy_dex, buy_price, sell_dex, sell_price) = if uniswap_price < quickswap_price {
            ("Uniswap V3", uniswap_price, "QuickSwap", quickswap_price)
        } else {
            ("QuickSwap", quickswap_price, "Uniswap V3", uniswap_price)
        };
        
        // Calculate price difference
        let price_diff_absolute = (sell_price - buy_price).abs();
        let price_diff_percent = (price_diff_absolute / buy_price) * 100.0;
        
        info!("Price analysis - Buy: {}@${:.6}, Sell: {}@${:.6}, Diff: {:.4}%", 
              buy_dex, buy_price, sell_dex, sell_price, price_diff_percent);
        
        // Check if difference is significant enough
        if price_diff_percent < 0.05 { // 0.05% minimum threshold
            info!("Price difference too small: {:.4}% < 0.05%", price_diff_percent);
            return Ok(None);
        }
        
        // Calculate detailed profit analysis
        let profit_analysis = self.calculate_detailed_profit(
            pair, buy_price, sell_price
        ).await?;
        
        // Check if profitable after all costs
        if profit_analysis.net_profit_usd > self.config.min_profit_threshold {
            info!("✅ PROFITABLE OPPORTUNITY: Net profit ${:.2} > threshold ${:.2}", 
                  profit_analysis.net_profit_usd, self.config.min_profit_threshold);
            
            let opportunity = ArbitrageOpportunity {
                id: uuid::Uuid::new_v4().to_string(),
                token_pair: pair.to_string(),
                dex_buy: buy_dex.to_string(),
                dex_sell: sell_dex.to_string(),
                price_buy: buy_price,
                price_sell: sell_price,
                trade_size_usd: self.config.trade_size_usdc,
                gross_profit_usd: profit_analysis.gross_profit_usd,
                gas_cost_usd: profit_analysis.gas_cost_usd,
                net_profit_usd: profit_analysis.net_profit_usd,
                price_difference_percent: price_diff_percent,
            };
            
            Ok(Some(opportunity))
        } else {
            info!("❌ Not profitable: Net profit ${:.2} <= threshold ${:.2}", 
                  profit_analysis.net_profit_usd, self.config.min_profit_threshold);
            Ok(None)
        }
    }
    
    async fn calculate_detailed_profit(&self, pair: &str, buy_price: f64, sell_price: f64) -> Result<ProfitAnalysis> {
        let trade_size_usd = self.config.trade_size_usdc;
        
        // Calculate token amount to trade
        let token_amount = trade_size_usd / buy_price;
        
        // Calculate revenue from selling
        let revenue_usd = token_amount * sell_price;
        
        // Gross profit
        let gross_profit_usd = revenue_usd - trade_size_usd;
        
        // Estimate gas costs for arbitrage transaction
        let gas_cost_usd = self.estimate_real_gas_cost(pair).await?;
        
        // Net profit after gas
        let net_profit_usd = gross_profit_usd - gas_cost_usd;
        
        info!("Profit calculation for {}:", pair);
        info!("  Trade size: ${:.2}", trade_size_usd);
        info!("  Token amount: {:.6}", token_amount);
        info!("  Revenue: ${:.2}", revenue_usd);
        info!("  Gross profit: ${:.2}", gross_profit_usd);
        info!("  Gas cost: ${:.2}", gas_cost_usd);
        info!("  Net profit: ${:.2}", net_profit_usd);
        
        Ok(ProfitAnalysis {
            gross_profit_usd,
            gas_cost_usd,
            net_profit_usd,
        })
    }
    
    async fn estimate_real_gas_cost(&self, pair: &str) -> Result<f64> {
        let estimated_gas_units = match pair {
            "WETH/USDC" => 350_000,
            "WBTC/USDC" => 380_000,
            _ => 350_000,
        };
        
        // Current gas price (could be fetched dynamically)
        let gas_price_gwei = 35.0; // Polygon typically has low gas costs
        
        // Current MATIC price (for gas cost calculation)
        let matic_price_usd = 0.65; // Could be fetched from price feed
        
        // Calculate gas cost in USD
        let gas_cost_matic = (estimated_gas_units as f64) * (gas_price_gwei / 1_000_000_000.0);
        let gas_cost_usd = gas_cost_matic * matic_price_usd;
        
        info!("Gas cost estimation: {} gas units × {} gwei × ${} MATIC = ${:.4}", 
              estimated_gas_units, gas_price_gwei, matic_price_usd, gas_cost_usd);
        
        Ok(gas_cost_usd)
    }

    pub async fn get_database_stats(&self) -> Result<()> {
        self.database.get_database_stats().await
    }

    pub async fn get_recent_opportunities(&self, limit: i32) -> Result<Vec<ArbitrageOpportunity>> {
        self.database.get_recent_opportunities(limit).await
    }
}

struct ProfitAnalysis {
    gross_profit_usd: f64,
    gas_cost_usd: f64,
    net_profit_usd: f64,
}
