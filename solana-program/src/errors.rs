use anchor_lang::prelude::*;

#[error_code]
pub enum FheSwapError {
    #[msg("Invalid direction")]
    InvalidDirection,
    #[msg("Invalid amount")]
    InvalidAmount,
    #[msg("Invalid XMR address length")]
    InvalidXmrAddress,
    #[msg("Swap already completed")]
    SwapAlreadyCompleted,
    #[msg("Insufficient funds")]
    InsufficientFunds,
    #[msg("Invalid ciphertext")]
    InvalidCiphertext,
    #[msg("Unauthorized")]
    Unauthorized,
}