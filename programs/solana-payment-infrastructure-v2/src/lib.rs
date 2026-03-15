pub mod constants;
pub mod errors;
pub mod events;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;
use crate::instructions::*;

declare_id!("Pay2vV6wZBNm1XGZ5Z5Z5Z5Z5Z5Z5Z5Z5Z5Z5Z5Z5Z5");

#[program]
pub mod solana_payment_infrastructure_v2 {
    use super::*;

    /// Initializes the global configuration or merchant state
    pub fn initialize(ctx: Context<Initialize>, merchant_label: String) -> Result<()> {
        instructions::initialize::handler(ctx, merchant_label)
    }

    /// Processes a payment from a customer to a merchant
    pub fn process_payment(ctx: Context<ProcessPayment>, amount: u64, reference_id: u64) -> Result<()> {
        instructions::payment::handler(ctx, amount, reference_id)
    }
}