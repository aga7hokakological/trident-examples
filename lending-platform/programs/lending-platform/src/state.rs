use anchor_lang::prelude::*;

#[account]
pub struct LendingPool {
    pub authority: Pubkey,
    pub total_deposits: u64,
    pub total_borrows: u64,
    pub interest_rate_bps: u64, // basis points e.g. 500 = 5%
    pub bump: u8,
}

impl LendingPool {
    pub const LEN: usize = 8 + 32 + 8 + 8 + 8 + 1;
}

#[account]
pub struct UserPosition {
    pub owner: Pubkey,
    pub deposited: u64,
    pub borrowed: u64,
    pub last_update_slot: u64,
    pub bump: u8,
}

impl UserPosition {
    pub const LEN: usize = 8 + 32 + 8 + 8 + 8 + 1;
}
