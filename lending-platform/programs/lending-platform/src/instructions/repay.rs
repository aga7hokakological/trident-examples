use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::state::{LendingPool, UserPosition};
use crate::constants::{POOL_SEED, POSITION_SEED};
use crate::error::LendingError;

pub fn repay(ctx: Context<Repay>, amount: u64) -> Result<()> {
    let position = &ctx.accounts.position;

    // BUG: no interest accrual — user repays exactly borrowed, protocol earns nothing
    require!(amount <= position.borrowed, LendingError::RepayOverflow);

    let cpi_ctx = CpiContext::new(
        system_program::ID,
        system_program::Transfer {
            from: ctx.accounts.user.to_account_info(),
            to: ctx.accounts.pool.to_account_info(),
        },
    );
    system_program::transfer(cpi_ctx, amount)?;

    let pool = &mut ctx.accounts.pool;
    pool.total_borrows = pool.total_borrows
        .checked_sub(amount)
        .ok_or(LendingError::MathOverflow)?;

    let position = &mut ctx.accounts.position;
    position.borrowed = position.borrowed
        .checked_sub(amount)
        .ok_or(LendingError::MathOverflow)?;
    position.last_update_slot = Clock::get()?.slot;

    Ok(())
}

#[derive(Accounts)]
pub struct Repay<'info> {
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
    )]
    pub position: Account<'info, UserPosition>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub system_program: Program<'info, System>,
}
