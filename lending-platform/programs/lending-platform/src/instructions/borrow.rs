use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::state::{LendingPool, UserPosition};
use crate::constants::{POOL_SEED, POSITION_SEED, COLLATERAL_FACTOR_BPS, BPS_DIVISOR};
use crate::error::LendingError;

pub fn borrow(ctx: Context<Borrow>, amount: u64) -> Result<()> {
    let position = &ctx.accounts.position;

    // BUG: collateral check uses deposited only, ignores existing borrows
    // so user can borrow multiple times up to deposited each time
    let max_borrow = position.deposited
        .checked_mul(COLLATERAL_FACTOR_BPS)
        .ok_or(LendingError::MathOverflow)?
        .checked_div(BPS_DIVISOR)
        .ok_or(LendingError::MathOverflow)?;

    require!(amount <= max_borrow, LendingError::InsufficientCollateral);

    let pool = &ctx.accounts.pool;
    let available = pool.total_deposits
        .checked_sub(pool.total_borrows)
        .ok_or(LendingError::InsufficientLiquidity)?;
    require!(amount <= available, LendingError::InsufficientLiquidity);

    // Transfer SOL from pool to user via direct lamport manipulation
    **ctx.accounts.pool.to_account_info().try_borrow_mut_lamports()? -= amount;
    **ctx.accounts.user.to_account_info().try_borrow_mut_lamports()? += amount;

    let pool = &mut ctx.accounts.pool;
    pool.total_borrows = pool.total_borrows
        .checked_add(amount)
        .ok_or(LendingError::MathOverflow)?;

    let position = &mut ctx.accounts.position;
    // BUG: position.borrowed never compared against max_borrow above
    position.borrowed = position.borrowed
        .checked_add(amount)
        .ok_or(LendingError::MathOverflow)?;
    position.last_update_slot = Clock::get()?.slot;

    Ok(())
}

#[derive(Accounts)]
pub struct Borrow<'info> {
    #[account(
        mut,
        seeds = [POOL_SEED],
        bump = pool.bump,
    )]
    pub pool: Account<'info, LendingPool>,

    #[account(
        mut,
        seeds = [POSITION_SEED, user.key().as_ref()],
        bump = position.bump,
        // BUG: missing constraint that position.owner == user.key()
        // any user can pass another user's position account
    )]
    pub position: Account<'info, UserPosition>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub system_program: Program<'info, System>,
}
