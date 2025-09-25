CREATE TABLE arbitrage_opportunities (
    id SERIAL PRIMARY KEY,
    timestamp TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    token_pair VARCHAR(100) NOT NULL,
    dex_buy VARCHAR(50) NOT NULL,
    dex_sell VARCHAR(50) NOT NULL,
    price_buy DECIMAL(20, 8) NOT NULL,
    price_sell DECIMAL(20, 8) NOT NULL,
    profit_usd DECIMAL(20, 2) NOT NULL,
    gas_cost_usd DECIMAL(20, 2) NOT NULL,
    net_profit_usd DECIMAL(20, 2) NOT NULL,
    trade_size_usd DECIMAL(20, 2) NOT NULL
);
