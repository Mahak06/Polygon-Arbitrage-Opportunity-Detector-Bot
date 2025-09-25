use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArbitrageOpportunity {
    pub id: String,
    pub token_pair: String,
    pub dex_buy: String,
    pub dex_sell: String,
    pub price_buy: f64,
    pub price_sell: f64,
    pub trade_size_usd: f64,
    pub gross_profit_usd: f64,
    pub gas_cost_usd: f64,
    pub net_profit_usd: f64,
    pub price_difference_percent: f64,
}

impl std::fmt::Display for ArbitrageOpportunity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} - Buy {} @ ${:.4}, Sell {} @ ${:.4}, Net Profit: ${:.2} ({:.2}%)",
            self.token_pair,
            self.dex_buy,
            self.price_buy,
            self.dex_sell,
            self.price_sell,
            self.net_profit_usd,
            self.price_difference_percent
        )
    }
}
