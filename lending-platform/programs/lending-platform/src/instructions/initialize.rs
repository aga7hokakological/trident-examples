use anchor_lang::prelude::*;
use crate::state::LendingPool;
use crate::constants::POOL_SEED;

pub fn initialize(ctx: Context<Initialize>, interest_rate_bps: u64) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    pool.authority = ctx.accounts.authority.key();
    pool.total_deposits = 0;
    pool.total_borrows = 0;
    pool.interest_rate_bps = interest_rate_bps;
    pool.bump = ctx.bumps.pool;
    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = authority,
        space = LendingPool::LEN,
        seeds = [POOL_SEED],
        bump,
    )]
    pub pool: Account<'info, LendingPool>,

    #[account(mut)]
    pub authority: Signer<'info>,

    pub system_program: Program<'info, System>,
}
