#[cfg(test)]
mod margin_calculator_tests {
    use rust_decimal::Decimal;
    use rust_decimal_macros::dec;

    struct PositionConfig {
        max_leverage: u8,
        min_margin_ratio: f64,
        liquidation_threshold: f64,
        maintenance_margin: f64,
    }

    struct MarginCalculator {
        config: PositionConfig,
    }

    impl MarginCalculator {
        fn new(config: PositionConfig) -> Self {
            Self { config }
        }

        fn calculate_margin(&self, size: Decimal, entry_price: Decimal, leverage: u8) -> Decimal {
            let position_value = size * entry_price;
            position_value / Decimal::from(leverage)
        }

        fn calculate_maintenance_margin(&self, position_value: Decimal) -> Decimal {
            position_value * Decimal::from_f64_retain(self.config.maintenance_margin).unwrap()
        }

        fn calculate_liquidation_price_long(
            &self,
            entry_price: Decimal,
            leverage: u8,
            maintenance_margin_ratio: Decimal,
        ) -> Decimal {
            let leverage_decimal = Decimal::from(leverage);
            entry_price * (dec!(1) - (dec!(1) / leverage_decimal) + maintenance_margin_ratio)
        }

        fn calculate_liquidation_price_short(
            &self,
            entry_price: Decimal,
            leverage: u8,
            maintenance_margin_ratio: Decimal,
        ) -> Decimal {
            let leverage_decimal = Decimal::from(leverage);
            entry_price * (dec!(1) + (dec!(1) / leverage_decimal) - maintenance_margin_ratio)
        }

        fn should_liquidate(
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

        fn validate_leverage(&self, leverage: u8) -> bool {
            leverage > 0 && leverage <= self.config.max_leverage
        }
    }

    #[test]
    fn test_calculate_margin() {
        let config = PositionConfig {
            max_leverage: 20,
            min_margin_ratio: 0.05,
            liquidation_threshold: 0.03,
            maintenance_margin: 0.04,
        };
        let calculator = MarginCalculator::new(config);

        let margin = calculator.calculate_margin(dec!(10), dec!(50000), 10);
        assert_eq!(margin, dec!(50000));
    }

    #[test]
    fn test_calculate_maintenance_margin() {
        let config = PositionConfig {
            max_leverage: 20,
            min_margin_ratio: 0.05,
            liquidation_threshold: 0.03,
            maintenance_margin: 0.04,
        };
        let calculator = MarginCalculator::new(config);

        let maintenance = calculator.calculate_maintenance_margin(dec!(100000));
        assert_eq!(maintenance, dec!(4000));
    }

    #[test]
    fn test_liquidation_price_long() {
        let config = PositionConfig {
            max_leverage: 20,
            min_margin_ratio: 0.05,
            liquidation_threshold: 0.03,
            maintenance_margin: 0.04,
        };
        let calculator = MarginCalculator::new(config);

        let liq_price = calculator.calculate_liquidation_price_long(
            dec!(50000),
            10,
            dec!(0.04),
        );
        
        // Entry: 50000, Leverage: 10x
        // Liquidation at: 50000 * (1 - 0.1 + 0.04) = 50000 * 0.94 = 47000
        assert_eq!(liq_price, dec!(47000));
    }

    #[test]
    fn test_liquidation_price_short() {
        let config = PositionConfig {
            max_leverage: 20,
            min_margin_ratio: 0.05,
            liquidation_threshold: 0.03,
            maintenance_margin: 0.04,
        };
        let calculator = MarginCalculator::new(config);

        let liq_price = calculator.calculate_liquidation_price_short(
            dec!(50000),
            10,
            dec!(0.04),
        );
        
        // Entry: 50000, Leverage: 10x
        // Liquidation at: 50000 * (1 + 0.1 - 0.04) = 50000 * 1.06 = 53000
        assert_eq!(liq_price, dec!(53000));
    }

    #[test]
    fn test_should_liquidate_long() {
        let config = PositionConfig {
            max_leverage: 20,
            min_margin_ratio: 0.05,
            liquidation_threshold: 0.03,
            maintenance_margin: 0.04,
        };
        let calculator = MarginCalculator::new(config);

        // Long position should liquidate when price drops below liquidation price
        assert!(calculator.should_liquidate(dec!(46000), dec!(47000), true));
        assert!(!calculator.should_liquidate(dec!(48000), dec!(47000), true));
    }

    #[test]
    fn test_should_liquidate_short() {
        let config = PositionConfig {
            max_leverage: 20,
            min_margin_ratio: 0.05,
            liquidation_threshold: 0.03,
            maintenance_margin: 0.04,
        };
        let calculator = MarginCalculator::new(config);

        // Short position should liquidate when price rises above liquidation price
        assert!(calculator.should_liquidate(dec!(54000), dec!(53000), false));
        assert!(!calculator.should_liquidate(dec!(52000), dec!(53000), false));
    }

    #[test]
    fn test_validate_leverage() {
        let config = PositionConfig {
            max_leverage: 20,
            min_margin_ratio: 0.05,
            liquidation_threshold: 0.03,
            maintenance_margin: 0.04,
        };
        let calculator = MarginCalculator::new(config);

        assert!(calculator.validate_leverage(1));
        assert!(calculator.validate_leverage(10));
        assert!(calculator.validate_leverage(20));
        assert!(!calculator.validate_leverage(0));
        assert!(!calculator.validate_leverage(21));
        assert!(!calculator.validate_leverage(100));
    }
}
