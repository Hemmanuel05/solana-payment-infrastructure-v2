use anchor_lang::prelude::*;

#[error_code]
pub enum PaymentError {
    #[msg("The fee percentage provided exceeds the maximum allowed limit.")]
    InvalidFeePercentage,
    #[msg("The payment amount must be greater than zero.")]
    AmountTooLow,
    #[msg("A mathematical overflow occurred during calculation.")]
    MathOverflow,
    #[msg("The provided order ID is too long.")]
    OrderIdTooLong,
    #[msg("Unauthorized access to the merchant configuration.")]
    Unauthorized,
}