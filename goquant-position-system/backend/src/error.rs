use thiserror::Error;

#[derive(Error, Debug)]
pub enum PositionError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Invalid leverage: {0}")]
    InvalidLeverage(u8),

    #[error("Insufficient margin")]
    InsufficientMargin,

    #[error("Position not found")]
    PositionNotFound,

    #[error("Liquidation threshold reached")]
    LiquidationRequired,

    #[error("Invalid position size")]
    InvalidSize,

    #[error("Configuration error: {0}")]
    Config(String),
}

pub type Result<T> = std::result::Result<T, PositionError>;
