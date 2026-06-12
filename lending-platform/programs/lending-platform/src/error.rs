use anchor_lang::prelude::*;

#[error_code]
pub enum LendingError {
    #[msg("Insufficient collateral to borrow")]
    InsufficientCollateral,
    #[msg("Insufficient pool liquidity")]
    InsufficientLiquidity,
    #[msg("Repay amount exceeds debt")]
    RepayOverflow,
    #[msg("Cannot withdraw more than deposited")]
    WithdrawOverflow,
    #[msg("Math overflow")]
    MathOverflow,
}
