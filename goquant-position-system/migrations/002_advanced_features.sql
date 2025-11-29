-- Advanced features for GoQuant Position System

-- Liquidations table
CREATE TABLE IF NOT EXISTS liquidations (
    id BIGSERIAL PRIMARY KEY,
    position_id BIGINT NOT NULL,
    user_id VARCHAR(255) NOT NULL,
    market VARCHAR(100) NOT NULL,
    size NUMERIC(20, 8) NOT NULL,
    liquidation_price NUMERIC(20, 8) NOT NULL,
    loss NUMERIC(20, 8) NOT NULL,
    liquidator VARCHAR(255),
    liquidated_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_liquidations_user_id ON liquidations(user_id);
CREATE INDEX idx_liquidations_liquidated_at ON liquidations(liquidated_at);

-- Margin calls table
CREATE TABLE IF NOT EXISTS margin_calls (
    id BIGSERIAL PRIMARY KEY,
    position_id BIGINT NOT NULL REFERENCES positions(id),
    user_id VARCHAR(255) NOT NULL,
    current_margin_ratio NUMERIC(10, 6) NOT NULL,
    required_margin_ratio NUMERIC(10, 6) NOT NULL,
    additional_margin_needed NUMERIC(20, 8) NOT NULL,
    status VARCHAR(50) DEFAULT 'active',
    created_at TIMESTAMPTZ DEFAULT NOW(),
    resolved_at TIMESTAMPTZ
);

CREATE INDEX idx_margin_calls_position_id ON margin_calls(position_id);
CREATE INDEX idx_margin_calls_status ON margin_calls(status);

-- User statistics table
CREATE TABLE IF NOT EXISTS user_stats (
    user_id VARCHAR(255) PRIMARY KEY,
    total_trades INT DEFAULT 0,
    winning_trades INT DEFAULT 0,
    losing_trades INT DEFAULT 0,
    total_pnl NUMERIC(20, 8) DEFAULT 0,
    total_volume NUMERIC(20, 8) DEFAULT 0,
    max_drawdown NUMERIC(20, 8) DEFAULT 0,
    win_rate NUMERIC(10, 4) DEFAULT 0,
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Funding rates table (for perpetual futures)
CREATE TABLE IF NOT EXISTS funding_rates (
    id BIGSERIAL PRIMARY KEY,
    market VARCHAR(100) NOT NULL,
    rate NUMERIC(10, 8) NOT NULL,
    timestamp TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_funding_rates_market_timestamp ON funding_rates(market, timestamp DESC);

-- System settings table
CREATE TABLE IF NOT EXISTS system_settings (
    key VARCHAR(100) PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Insert default settings
INSERT INTO system_settings (key, value) VALUES
    ('max_leverage', '20'),
    ('min_margin_ratio', '0.05'),
    ('liquidation_threshold', '0.03'),
    ('maintenance_margin', '0.04')
ON CONFLICT (key) DO NOTHING;

-- Function to update user stats after trade
CREATE OR REPLACE FUNCTION update_user_stats()
RETURNS TRIGGER AS $$
BEGIN
    INSERT INTO user_stats (user_id, total_trades, winning_trades, losing_trades, total_pnl, total_volume)
    VALUES (
        NEW.user_id,
        1,
        CASE WHEN NEW.realized_pnl > 0 THEN 1 ELSE 0 END,
        CASE WHEN NEW.realized_pnl < 0 THEN 1 ELSE 0 END,
        NEW.realized_pnl,
        ABS(NEW.size * NEW.entry_price)
    )
    ON CONFLICT (user_id) DO UPDATE SET
        total_trades = user_stats.total_trades + 1,
        winning_trades = user_stats.winning_trades + CASE WHEN NEW.realized_pnl > 0 THEN 1 ELSE 0 END,
        losing_trades = user_stats.losing_trades + CASE WHEN NEW.realized_pnl < 0 THEN 1 ELSE 0 END,
        total_pnl = user_stats.total_pnl + NEW.realized_pnl,
        total_volume = user_stats.total_volume + ABS(NEW.size * NEW.entry_price),
        win_rate = CASE 
            WHEN (user_stats.total_trades + 1) > 0 
            THEN (user_stats.winning_trades + CASE WHEN NEW.realized_pnl > 0 THEN 1 ELSE 0 END)::NUMERIC / (user_stats.total_trades + 1) * 100
            ELSE 0 
        END,
        updated_at = NOW();
    
    RETURN NEW;
END;
$$ language 'plpgsql';

CREATE TRIGGER update_user_stats_on_trade AFTER INSERT ON trades
    FOR EACH ROW EXECUTE FUNCTION update_user_stats();
