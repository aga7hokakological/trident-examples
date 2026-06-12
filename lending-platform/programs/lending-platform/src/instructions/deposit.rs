use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::state::{LendingPool, UserPosition};
use crate::constants::{POOL_SEED, POSITION_SEED};

pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    let pool_info = ctx.accounts.pool.to_account_info();
    let user_info = ctx.accounts.user.to_account_info();

    // Transfer SOL from user to pool
    let cpi_ctx = CpiContext::new(
        system_program::ID,
        system_program::Transfer {
            from: user_info,
            to: pool_info,
        },
    );
    system_program::transfer(cpi_ctx, amount)?;

    let pool = &mut ctx.accounts.pool;
    // BUG: unchecked addition — can overflow if total_deposits near u64::MAX
    pool.total_deposits = pool.total_deposits + amount;

    let position = &mut ctx.accounts.position;
    position.bump = ctx.bumps.position;
    position.owner = ctx.accounts.user.key();
    // BUG: unchecked addition on position too
    position.deposited = position.deposited + amount;
    position.last_update_slot = Clock::get()?.slot;

    Ok(())
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(
        mut,
        seeds = [POOL_SEED],
        bump = pool.bump,
    )]
    pub pool: Account<'info, LendingPool>,

    #[account(
        init_if_needed,
        payer = user,
        space = UserPosition::LEN,
        seeds = [POSITION_SEED, user.key().as_ref()],
        bump,
    )]
    pub position: Account<'info, UserPosition>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub system_program: Program<'info, System>,
}
