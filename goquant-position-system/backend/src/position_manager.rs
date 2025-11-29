use sqlx::PgPool;
use rust_decimal::Decimal;
use chrono::{DateTime, Utc};
use anyhow::Result;

#[derive(Clone)]
pub struct PositionManager {
    db_pool: PgPool,
    margin_calculator: crate::margin_calculator::MarginCalculator,
    pnl_tracker: crate::pnl_tracker::PnlTracker,
}

#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, serde::Deserialize)]
pub struct Position {
    pub id: i64,
    pub user_id: String,
    pub market: String,
    pub size: Decimal,
    pub leverage: i16,
    pub is_long: bool,
    pub entry_price: Decimal,
    pub margin: Decimal,
    pub unrealized_pnl: Decimal,
    pub liquidation_price: Decimal,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl PositionManager {
    pub fn new(
        db_pool: PgPool,
        margin_calculator: crate::margin_calculator::MarginCalculator,
        pnl_tracker: crate::pnl_tracker::PnlTracker,
    ) -> Self {
        Self {
            db_pool,
            margin_calculator,
            pnl_tracker,
        }
    }

    /// Open a new position
    pub async fn open_position(
        &self,
        user_id: &str,
        market: &str,
        size: Decimal,
        leverage: u8,
        is_long: bool,
        entry_price: Decimal,
    ) -> Result<Position> {
        // Validate leverage
        if !self.margin_calculator.validate_leverage(leverage) {
            return Err(anyhow::anyhow!("Invalid leverage"));
        }

        // Calculate margin and liquidation price
        let margin = self.margin_calculator.calculate_margin(size, entry_price, leverage);
        let maintenance_margin_ratio = Decimal::from_f64_retain(0.04).unwrap();
        
        let liquidation_price = if is_long {
            self.margin_calculator.calculate_liquidation_price_long(
                entry_price,
                leverage,
                maintenance_margin_ratio,
            )
        } else {
            self.margin_calculator.calculate_liquidation_price_short(
                entry_price,
                leverage,
                maintenance_margin_ratio,
            )
        };

        // Insert position into database
        let position = sqlx::query_as::<_, Position>(
            r#"
            INSERT INTO positions (user_id, market, size, leverage, is_long, entry_price, margin, liquidation_price)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(market)
        .bind(size)
        .bind(leverage as i16)
        .bind(is_long)
        .bind(entry_price)
        .bind(margin)
        .bind(liquidation_price)
        .fetch_one(&self.db_pool)
        .await?;

        Ok(position)
    }

    /// Get position by ID
    pub async fn get_position(&self, position_id: i64) -> Result<Option<Position>> {
        let position = sqlx::query_as::<_, Position>("SELECT * FROM positions WHERE id = $1")
            .bind(position_id)
            .fetch_optional(&self.db_pool)
            .await?;

        Ok(position)
    }

    /// Get all positions for a user
    pub async fn get_user_positions(&self, user_id: &str) -> Result<Vec<Position>> {
        let positions = sqlx::query_as::<_, Position>(
            "SELECT * FROM positions WHERE user_id = $1 ORDER BY created_at DESC"
        )
        .bind(user_id)
        .fetch_all(&self.db_pool)
        .await?;

        Ok(positions)
    }

    /// Update position with current price
    pub async fn update_position_pnl(
        &self,
        position_id: i64,
        current_price: Decimal,
    ) -> Result<Position> {
        let position = self.get_position(position_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("Position not found"))?;

        let unrealized_pnl = self.pnl_tracker.calculate_unrealized_pnl(
            position.size,
            position.entry_price,
            current_price,
            position.is_long,
        );

        let updated_position = sqlx::query_as::<_, Position>(
            r#"
            UPDATE positions
            SET unrealized_pnl = $1, updated_at = NOW()
            WHERE id = $2
            RETURNING *
            "#,
        )
        .bind(unrealized_pnl)
        .bind(position_id)
        .fetch_one(&self.db_pool)
        .await?;

        Ok(updated_position)
    }

    /// Close a position
    pub async fn close_position(&self, position_id: i64, exit_price: Decimal) -> Result<Decimal> {
        let position = self.get_position(position_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("Position not found"))?;

        let realized_pnl = self.pnl_tracker.calculate_unrealized_pnl(
            position.size,
            position.entry_price,
            exit_price,
            position.is_long,
        );

        // Delete position
        sqlx::query("DELETE FROM positions WHERE id = $1")
            .bind(position_id)
            .execute(&self.db_pool)
            .await?;

        Ok(realized_pnl)
    }
}
