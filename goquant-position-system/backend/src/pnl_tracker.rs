use rust_decimal::Decimal;
use sqlx::PgPool;

#[derive(Clone)]
pub struct PnlTracker {
    db_pool: PgPool,
}

impl PnlTracker {
    pub fn new(db_pool: PgPool) -> Self {
        Self { db_pool }
    }

    /// Calculate unrealized P&L
    pub fn calculate_unrealized_pnl(
        &self,
        size: Decimal,
        entry_price: Decimal,
        current_price: Decimal,
        is_long: bool,
    ) -> Decimal {
        let price_diff = if is_long {
            current_price - entry_price
        } else {
            entry_price - current_price
        };

        size * price_diff
    }

    /// Calculate realized P&L
    pub fn calculate_realized_pnl(
        &self,
        size: Decimal,
        entry_price: Decimal,
        exit_price: Decimal,
        is_long: bool,
    ) -> Decimal {
        self.calculate_unrealized_pnl(size, entry_price, exit_price, is_long)
    }

    /// Calculate ROI percentage
    pub fn calculate_roi(
        &self,
        pnl: Decimal,
        initial_margin: Decimal,
    ) -> Decimal {
        if initial_margin.is_zero() {
            return Decimal::ZERO;
        }
        (pnl / initial_margin) * Decimal::from(100)
    }

    /// Get total P&L for a user
    pub async fn get_user_total_pnl(&self, user_id: &str) -> Result<Decimal, sqlx::Error> {
        let result: Option<Decimal> = sqlx::query_scalar(
            "SELECT COALESCE(SUM(unrealized_pnl), 0) FROM positions WHERE user_id = $1"
        )
        .bind(user_id)
        .fetch_one(&self.db_pool)
        .await?;

        Ok(result.unwrap_or(Decimal::ZERO))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_calculate_unrealized_pnl_long() {
        // Create a mock pool - actual db not needed for this calculation test
        let db_pool = PgPool::connect_lazy("").unwrap();
        let tracker = PnlTracker { db_pool };
        let pnl = tracker.calculate_unrealized_pnl(
            dec!(10),
            dec!(50000),
            dec!(51000),
            true,
        );
        assert_eq!(pnl, dec!(10000));
    }

    #[test]
    fn test_calculate_unrealized_pnl_short() {
        let db_pool = PgPool::connect_lazy("").unwrap();
        let tracker = PnlTracker { db_pool };
        let pnl = tracker.calculate_unrealized_pnl(
            dec!(10),
            dec!(50000),
            dec!(49000),
            false,
        );
        assert_eq!(pnl, dec!(10000));
    }
}
