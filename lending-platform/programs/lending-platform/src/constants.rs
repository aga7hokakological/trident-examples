use anchor_lang::prelude::*;

#[constant]
pub const POOL_SEED: &[u8] = b"lending_pool";

#[constant]
pub const POSITION_SEED: &[u8] = b"user_position";

// BUG: collateral factor is 100% — allows borrowing full deposit value, no safety margin
pub const COLLATERAL_FACTOR_BPS: u64 = 10_000; // should be ~7500 (75%)

pub const BPS_DIVISOR: u64 = 10_000;
