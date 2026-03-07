use anchor_lang::prelude::*;

pub mod constants;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("PayV2xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx");

#[program]
pub mod solana_payment_infrastructure_v2 {
    use super::*;

    pub fn initialize_merchant(
        ctx: Context<InitializeMerchant>,
        merchant_id: String,
        name: String,
    ) -> Result<()> {
        instructions::initialize_merchant(ctx, merchant_id, name)
    }
}