pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;
use instructions::*;

declare_id!("PayV2xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx");

#[program]
pub mod solana_payment_infrastructure_v2 {
    use super::*;

    pub fn initialize_merchant(ctx: Context<InitializeMerchant>, fee_percentage: u16) -> Result<()> {
        instructions::initialize::handler(ctx, fee_percentage)
    }

    pub fn process_payment(ctx: Context<ProcessPayment>, amount: u64, order_id: String) -> Result<()> {
        instructions::payment::handler(ctx, amount, order_id)
    }
}