use anchor_lang::prelude::*;

declare_id!("GoQuNTPosManSysxxxxxxxxxxxxxxxxxxxxxxxxxx");

#[program]
pub mod position_program {
    use super::*;

    pub fn initialize_position(
        ctx: Context<InitializePosition>,
        size: i64,
        leverage: u8,
        is_long: bool,
    ) -> Result<()> {
        let position = &mut ctx.accounts.position;
        position.owner = ctx.accounts.owner.key();
        position.size = size;
        position.leverage = leverage;
        position.is_long = is_long;
        position.entry_price = 0; // Will be set by oracle
        position.margin = 0;
        position.unrealized_pnl = 0;
        position.liquidation_price = 0;
        position.timestamp = Clock::get()?.unix_timestamp;
        
        msg!("Position initialized: size={}, leverage={}, is_long={}", size, leverage, is_long);
        Ok(())
    }

    pub fn update_position(
        ctx: Context<UpdatePosition>,
        size: i64,
        current_price: u64,
    ) -> Result<()> {
        let position = &mut ctx.accounts.position;
        
        // Calculate unrealized P&L
        let price_diff = if position.is_long {
            current_price as i64 - position.entry_price
        } else {
            position.entry_price - current_price as i64
        };
        
        position.unrealized_pnl = (price_diff * position.size) / 1_000_000;
        position.size += size;
        
        msg!("Position updated: new_size={}, unrealized_pnl={}", position.size, position.unrealized_pnl);
        Ok(())
    }

    pub fn close_position(ctx: Context<ClosePosition>, exit_price: u64) -> Result<()> {
        let position = &mut ctx.accounts.position;
        
        // Calculate final P&L
        let price_diff = if position.is_long {
            exit_price as i64 - position.entry_price
        } else {
            position.entry_price - exit_price as i64
        };
        
        let realized_pnl = (price_diff * position.size) / 1_000_000;
        
        msg!("Position closed: realized_pnl={}", realized_pnl);
        
        // Reset position
        position.size = 0;
        position.unrealized_pnl = 0;
        
        Ok(())
    }

    pub fn liquidate_position(ctx: Context<LiquidatePosition>) -> Result<()> {
        let position = &ctx.accounts.position;
        
        // Check if position should be liquidated
        require!(
            position.margin < position.liquidation_price as i64,
            ErrorCode::NotLiquidatable
        );
        
        msg!("Position liquidated for owner: {}", position.owner);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializePosition<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Position::INIT_SPACE
    )]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdatePosition<'info> {
    #[account(
        mut,
        has_one = owner
    )]
    pub position: Account<'info, Position>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct ClosePosition<'info> {
    #[account(
        mut,
        has_one = owner,
        close = owner
    )]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct LiquidatePosition<'info> {
    #[account(mut)]
    pub position: Account<'info, Position>,
    pub liquidator: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub owner: Pubkey,
    pub size: i64,
    pub leverage: u8,
    pub is_long: bool,
    pub entry_price: i64,
    pub margin: i64,
    pub unrealized_pnl: i64,
    pub liquidation_price: u64,
    pub timestamp: i64,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Position cannot be liquidated yet")]
    NotLiquidatable,
    #[msg("Insufficient margin")]
    InsufficientMargin,
    #[msg("Invalid leverage")]
    InvalidLeverage,
}
