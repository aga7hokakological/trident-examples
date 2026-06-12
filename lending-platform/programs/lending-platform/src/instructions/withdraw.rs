use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::state::{LendingPool, UserPosition};
use crate::constants::{POOL_SEED, POSITION_SEED};
use crate::error::LendingError;

pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let position = &ctx.accounts.position;

    require!(amount <= position.deposited, LendingError::WithdrawOverflow);

    // BUG: no check that withdrawal doesn't under-collateralize existing borrow
    // user can withdraw all deposits while still having active loans

    let pool = &ctx.accounts.pool;
    let pool_bump = pool.bump;
    let pool_seeds: &[&[u8]] = &[POOL_SEED, &[pool_bump]];
    let signer = &[pool_seeds];

    let cpi_ctx = CpiContext::new_with_signer(
        system_program::ID,
        system_program::Transfer {
            from: ctx.accounts.pool.to_account_info(),
            to: ctx.accounts.user.to_account_info(),
        },
        signer,
    );
    system_program::transfer(cpi_ctx, amount)?;

    let pool = &mut ctx.accounts.pool;
    pool.total_deposits = pool.total_deposits
        .checked_sub(amount)
        .ok_or(LendingError::MathOverflow)?;

    let position = &mut ctx.accounts.position;
    position.deposited = position.deposited
        .checked_sub(amount)
        .ok_or(LendingError::MathOverflow)?;
    position.last_update_slot = Clock::get()?.slot;

    Ok(())
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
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
