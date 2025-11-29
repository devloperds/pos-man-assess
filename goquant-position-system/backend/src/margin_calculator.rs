use crate::config::PositionConfig;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

#[derive(Clone)]
pub struct MarginCalculator {
    config: PositionConfig,
}

impl MarginCalculator {
    pub fn new(config: &crate::config::Config) -> Self {
        Self {
            config: config.position.clone(),
        }
    }

    /// Calculate required margin for a position
    pub fn calculate_margin(
        &self,
        size: Decimal,
        entry_price: Decimal,
        leverage: u8,
    ) -> Decimal {
        let position_value = size * entry_price;
        position_value / Decimal::from(leverage)
    }

    /// Calculate maintenance margin
    pub fn calculate_maintenance_margin(&self, position_value: Decimal) -> Decimal {
        position_value * Decimal::from_f64_retain(self.config.maintenance_margin).unwrap()
    }

    /// Calculate liquidation price for long position
    pub fn calculate_liquidation_price_long(
        &self,
        entry_price: Decimal,
        leverage: u8,
        maintenance_margin_ratio: Decimal,
    ) -> Decimal {
        let leverage_decimal = Decimal::from(leverage);
        entry_price * (dec!(1) - (dec!(1) / leverage_decimal) + maintenance_margin_ratio)
    }

    /// Calculate liquidation price for short position
    pub fn calculate_liquidation_price_short(
        &self,
        entry_price: Decimal,
        leverage: u8,
        maintenance_margin_ratio: Decimal,
    ) -> Decimal {
        let leverage_decimal = Decimal::from(leverage);
        entry_price * (dec!(1) + (dec!(1) / leverage_decimal) - maintenance_margin_ratio)
    }

    /// Check if position should be liquidated
    pub fn should_liquidate(
        &self,
        current_price: Decimal,
        liquidation_price: Decimal,
        is_long: bool,
    ) -> bool {
        if is_long {
            current_price <= liquidation_price
        } else {
            current_price >= liquidation_price
        }
    }

    /// Calculate margin ratio
    pub fn calculate_margin_ratio(
        &self,
        margin: Decimal,
        unrealized_pnl: Decimal,
        position_value: Decimal,
    ) -> Decimal {
        if position_value.is_zero() {
            return Decimal::ZERO;
        }
        (margin + unrealized_pnl) / position_value
    }

    /// Validate leverage
    pub fn validate_leverage(&self, leverage: u8) -> bool {
        leverage > 0 && leverage <= self.config.max_leverage
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_margin() {
        let config = PositionConfig {
            max_leverage: 20,
            min_margin_ratio: 0.05,
            liquidation_threshold: 0.03,
            maintenance_margin: 0.04,
        };
        let calc = MarginCalculator {
            config: config.clone(),
        };

        let margin = calc.calculate_margin(dec!(100), dec!(50000), 10);
        assert_eq!(margin, dec!(500000));
    }
}
