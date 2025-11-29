-- Initial schema for GoQuant Position System

-- Positions table
CREATE TABLE IF NOT EXISTS positions (
    id BIGSERIAL PRIMARY KEY,
    user_id VARCHAR(255) NOT NULL,
    market VARCHAR(100) NOT NULL,
    size NUMERIC(20, 8) NOT NULL,
    leverage SMALLINT NOT NULL,
    is_long BOOLEAN NOT NULL,
    entry_price NUMERIC(20, 8) NOT NULL,
    margin NUMERIC(20, 8) NOT NULL,
    unrealized_pnl NUMERIC(20, 8) DEFAULT 0,
    liquidation_price NUMERIC(20, 8) NOT NULL,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Indexes
CREATE INDEX idx_positions_user_id ON positions(user_id);
CREATE INDEX idx_positions_market ON positions(market);
CREATE INDEX idx_positions_created_at ON positions(created_at);

-- Trades table (historical record)
CREATE TABLE IF NOT EXISTS trades (
    id BIGSERIAL PRIMARY KEY,
    user_id VARCHAR(255) NOT NULL,
    market VARCHAR(100) NOT NULL,
    size NUMERIC(20, 8) NOT NULL,
    leverage SMALLINT NOT NULL,
    is_long BOOLEAN NOT NULL,
    entry_price NUMERIC(20, 8) NOT NULL,
    exit_price NUMERIC(20, 8) NOT NULL,
    realized_pnl NUMERIC(20, 8) NOT NULL,
    margin NUMERIC(20, 8) NOT NULL,
    opened_at TIMESTAMPTZ NOT NULL,
    closed_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_trades_user_id ON trades(user_id);
CREATE INDEX idx_trades_closed_at ON trades(closed_at);

-- Price history table
CREATE TABLE IF NOT EXISTS price_history (
    id BIGSERIAL PRIMARY KEY,
    market VARCHAR(100) NOT NULL,
    price NUMERIC(20, 8) NOT NULL,
    timestamp TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_price_history_market_timestamp ON price_history(market, timestamp DESC);

-- Update trigger for positions
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ language 'plpgsql';

CREATE TRIGGER update_positions_updated_at BEFORE UPDATE ON positions
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
