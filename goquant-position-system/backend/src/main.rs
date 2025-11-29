mod api;
mod config;
mod database;
mod error;
mod margin_calculator;
mod pnl_tracker;
mod position_manager;
mod position_monitor;
mod websocket;

use anyhow::Result;
use config::Config;
use tracing::{info, Level};
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    info!("Starting GoQuant Position System");

    // Load configuration
    let config = Config::load()?;
    info!("Configuration loaded successfully");

    // Initialize database
    let db_pool = database::init_pool(&config.database.url).await?;
    info!("Database connection pool initialized");

    // Run migrations
    sqlx::migrate!("../migrations")
        .run(&db_pool)
        .await?;
    info!("Database migrations completed");

    // Initialize components
    let margin_calculator = margin_calculator::MarginCalculator::new(&config);
    let pnl_tracker = pnl_tracker::PnlTracker::new(db_pool.clone());
    let position_manager = position_manager::PositionManager::new(
        db_pool.clone(),
        margin_calculator,
        pnl_tracker,
    );

    // Start position monitor
    let monitor = position_monitor::PositionMonitor::new(
        position_manager.clone(),
        config.monitoring.update_interval_ms,
    );
    tokio::spawn(async move {
        monitor.start().await;
    });

    // Start WebSocket server
    let ws_addr = format!("{}:{}", config.server.host, config.server.websocket_port);
    tokio::spawn(async move {
        websocket::start_websocket_server(&ws_addr).await;
    });
    info!("WebSocket server started on {}", ws_addr);

    // Start HTTP API server
    let api_addr = format!("{}:{}", config.server.host, config.server.port);
    info!("Starting API server on {}", api_addr);
    api::start_server(&api_addr, position_manager, db_pool).await?;

    Ok(())
}
