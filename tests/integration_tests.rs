use tokio::time::Duration;
use polygon_arbitrage_bot::price_fetcher::PriceFetcher;
use polygon_arbitrage_bot::config::Config;

#[tokio::test]
async fn test_price_fetcher_creation() {
    let rpc_url = "https://polygon-rpc.com/";
    let result = PriceFetcher::new(rpc_url).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_config_loading() {
    // Test configuration loading
    std::env::set_var("DATABASE_URL", "postgresql://test:test@localhost/test");
    std::env::set_var("POLYGON_RPC_URL", "https://polygon-rpc.com/");
    std::env::set_var("MIN_PROFIT_THRESHOLD", "10.0");
    std::env::set_var("TRADE_SIZE_USDC", "1000.0");
    std::env::set_var("CHECK_INTERVAL_MS", "5000");
    
    let config = Config::from_env();
    assert!(config.is_ok());
}

#[tokio::test(start_paused = true)]
async fn test_with_time_control() {
    // Test with controlled time
    tokio::time::advance(Duration::from_secs(60)).await;
    assert!(true); // Placeholder
}
