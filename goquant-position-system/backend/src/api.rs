use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use sqlx::PgPool;
use serde::{Deserialize, Serialize};
use rust_decimal::Decimal;
use std::sync::Arc;
use tower_http::cors::CorsLayer;

use crate::position_manager::{PositionManager, Position};

pub struct AppState {
    position_manager: PositionManager,
    db_pool: PgPool,
}

#[derive(Deserialize)]
pub struct OpenPositionRequest {
    user_id: String,
    market: String,
    size: Decimal,
    leverage: u8,
    is_long: bool,
    entry_price: Decimal,
}

#[derive(Deserialize)]
pub struct ClosePositionRequest {
    exit_price: Decimal,
}

#[derive(Serialize)]
pub struct ApiResponse<T> {
    success: bool,
    data: Option<T>,
    error: Option<String>,
}

pub async fn start_server(
    addr: &str,
    position_manager: PositionManager,
    db_pool: PgPool,
) -> anyhow::Result<()> {
    let state = Arc::new(AppState {
        position_manager,
        db_pool,
    });

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/positions", post(open_position))
        .route("/positions/:id", get(get_position))
        .route("/positions/:id/close", post(close_position))
        .route("/users/:user_id/positions", get(get_user_positions))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health_check() -> Json<ApiResponse<String>> {
    Json(ApiResponse {
        success: true,
        data: Some("OK".to_string()),
        error: None,
    })
}

async fn open_position(
    State(state): State<Arc<AppState>>,
    Json(req): Json<OpenPositionRequest>,
) -> Result<Json<ApiResponse<Position>>, StatusCode> {
    match state.position_manager.open_position(
        &req.user_id,
        &req.market,
        req.size,
        req.leverage,
        req.is_long,
        req.entry_price,
    ).await {
        Ok(position) => Ok(Json(ApiResponse {
            success: true,
            data: Some(position),
            error: None,
        })),
        Err(e) => Ok(Json(ApiResponse {
            success: false,
            data: None,
            error: Some(e.to_string()),
        })),
    }
}

async fn get_position(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> Result<Json<ApiResponse<Position>>, StatusCode> {
    match state.position_manager.get_position(id).await {
        Ok(Some(position)) => Ok(Json(ApiResponse {
            success: true,
            data: Some(position),
            error: None,
        })),
        Ok(None) => Ok(Json(ApiResponse {
            success: false,
            data: None,
            error: Some("Position not found".to_string()),
        })),
        Err(e) => Ok(Json(ApiResponse {
            success: false,
            data: None,
            error: Some(e.to_string()),
        })),
    }
}

async fn close_position(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
    Json(req): Json<ClosePositionRequest>,
) -> Result<Json<ApiResponse<Decimal>>, StatusCode> {
    match state.position_manager.close_position(id, req.exit_price).await {
        Ok(pnl) => Ok(Json(ApiResponse {
            success: true,
            data: Some(pnl),
            error: None,
        })),
        Err(e) => Ok(Json(ApiResponse {
            success: false,
            data: None,
            error: Some(e.to_string()),
        })),
    }
}

async fn get_user_positions(
    State(state): State<Arc<AppState>>,
    Path(user_id): Path<String>,
) -> Result<Json<ApiResponse<Vec<Position>>>, StatusCode> {
    match state.position_manager.get_user_positions(&user_id).await {
        Ok(positions) => Ok(Json(ApiResponse {
            success: true,
            data: Some(positions),
            error: None,
        })),
        Err(e) => Ok(Json(ApiResponse {
            success: false,
            data: None,
            error: Some(e.to_string()),
        })),
    }
}
