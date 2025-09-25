# Polygon Arbitrage Bot

A high-performance Rust bot that detects and logs profitable arbitrage opportunities on the Polygon network by comparing token prices across multiple Decentralized Exchanges (DEXes). The bot continuously monitors price differences and stores detected opportunities in a persistent SQLite database.

## 🎯 Project Overview

This bot implements a comprehensive arbitrage detection system that:

- **Real-time Price Monitoring**: Fetches live token prices from multiple DEXes (Uniswap V3, QuickSwap)
- **Profitable Opportunity Detection**: Identifies significant price differences across exchanges
- **Advanced Profit Calculation**: Accounts for gas costs, trade size, and minimum profit thresholds
- **Database Persistence**: Stores all detected opportunities with complete transaction details
- **Comprehensive Logging**: Provides detailed terminal output and database statistics

## 🛠️ Technology Stack

- **Language**: Rust
- **Blockchain**: Polygon Network
- **Database**: SQLite with SQLx ORM
- **HTTP Client**: Reqwest
- **Logging**: Tracing framework
- **Target Tokens**: WETH, WBTC, USDC

## 📊 Key Features

### Multi-DEX Price Fetching
- Connects to Polygon RPC nodes for real-time price data
- Supports major DEXes: Uniswap V3, QuickSwap
- Handles multiple trading pairs: WETH/USDC, WBTC/USDC
- Implements robust error handling and fallback mechanisms

### Intelligent Arbitrage Detection
- Calculates price differences with precision
- Applies configurable minimum profit thresholds
- Accounts for realistic gas cost estimation
- Generates unique opportunity IDs for tracking

### Database Storage & Analytics
- Persistent SQLite database for opportunity history
- Comprehensive schema with indexes for performance
- Real-time statistics and reporting
- Query capabilities for historical analysis

### Configuration Management
- Environment variable-based configuration
- Flexible parameter adjustment (profit thresholds, trade sizes)
- RPC URL configuration for different providers
- Configurable monitoring intervals

## 🚀 Getting Started

### Prerequisites

- [Rust](https://rustup.rs/) (latest stable version)
- Polygon RPC URL (Alchemy, Infura, or public endpoint)
- SQLite3 (for database verification)

### Installation

1. **Clone the repository**:
   ```bash
   git clone https://github.com/Mahak06/Polygon-Arbitrage-Opportunity-Detector-Bot.git
   cd polygon-arbitrage-bot
   ```

2. **Set up environment variables**:
   Create a `.env` file in the project root:
   ```env
   DATABASE_URL=sqlite:arbitrage_bot.db
   POLYGON_RPC_URL=https://polygon-rpc.com
   MIN_PROFIT_THRESHOLD=5.0
   TRADE_SIZE_USDC=1000.0
   CHECK_INTERVAL_MS=5000
   RUST_LOG=info
   ```

3. **Build the project**:
   ```bash
   cargo build --release
   ```

4. **Run the bot**:
   ```bash
   cargo run --release
   ```

## 📊 Output Examples

### Terminal Output
```
🚀 Starting Polygon Arbitrage Bot with Database Storage
✅ Configuration loaded successfully
✅ Real database connection established successfully
✅ Database migrations completed successfully

📊 DATABASE STATISTICS
========================
Total Opportunities: 0
Total Profit: $0.00
Average Profit: $0.00
Recent (1h): 0
========================

🔍 Starting arbitrage monitoring loop (checking every 5000ms)

🚨 ARBITRAGE OPPORTUNITY DETECTED AND STORED:
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
📊 Pair: WETH/USDC
💰 Buy on: Uniswap V3 @ $1985.000000
💸 Sell on: QuickSwap @ $2014.000000
📈 Price Difference: 1.4616%
💵 Trade Size: $1000.00
🟢 Gross Profit: $14.61
⛽ Gas Cost: $0.23
✅ NET PROFIT: $14.38
🆔 UUID: 550e8400-e29b-41d4-a716-446655440000
💾 Database ID: 1
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
```


## 🧪 Testing

Run the test suite:
```bash
cargo test
```

Run integration tests:
```bash
cargo test --test integration_tests
```

## 📈 Database Verification

Verify stored opportunities:
```bash
sqlite3 arbitrage_bot.db
.tables
SELECT COUNT(*) FROM arbitrage_opportunities;
SELECT * FROM arbitrage_opportunities ORDER BY timestamp DESC LIMIT 5;
```

## 🔧 Development

### Building for Development
```bash
cargo build
cargo run
```


## 🚨 Important Notes

- **Simulation Only**: This bot simulates arbitrage calculations and does not execute actual trades
- **Educational Purpose**: Designed for learning and research purposes
- **Real Data**: Fetches real price data from Polygon DEXes
- **Database Persistence**: All opportunities are stored for historical analysis


## 📝 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.


## 📞 Support

If you encounter any issues or have questions:

1. Check the [Issues](https://github.com/Mahak06/Polygon-Arbitrage-Opportunity-Detector-Bot.git/issues) section
2. Review the database diagnostic tools in the repository
3. Ensure all environment variables are correctly set
4. Verify your Polygon RPC URL is accessible

## 🎉 Acknowledgments

- Polygon Network for providing a robust DeFi ecosystem
- Uniswap and QuickSwap for their open DEX protocols
- The Rust community for excellent tooling and libraries