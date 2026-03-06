use anchor_lang::prelude::*;

pub mod constants;
pub mod state;
pub mod instructions;

use instructions::*;

declare_id!("Pay2Wv6mpxvQ9Z7v5p5G8t2vX9B7f7M7k8X2X2X2X2X");

#[program]
pub mod solana_payment_infrastructure_v2 {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, admin_fee: u16) -> Result<()> {
        instructions::handle_initialize(ctx, admin_fee)
    }

    pub fn create_merchant(ctx: Context<CreateMerchant>, name: String) -> Result<()> {
        instructions::handle_create_merchant(ctx, name)
    }
}