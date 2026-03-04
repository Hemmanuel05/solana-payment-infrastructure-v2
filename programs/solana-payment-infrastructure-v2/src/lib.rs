use anchor_lang::prelude::*;

pub mod constants;
pub mod state;
pub mod instructions;

use instructions::*;

declare_id!("7zE8U7F7Y5kYm5u8zZ6yLqW8xV4P1eG2sK9jN3mB1aR0");

#[program]
pub mod solana_payment_infrastructure_v2 {
    use super::*;

    pub fn initialize_merchant(
        ctx: Context<InitializeMerchant>,
        merchant_id: String,
        fee_bps: u16,
    ) -> Result<()> {
        instructions::handle_initialize_merchant(ctx, merchant_id, fee_bps)
    }
}