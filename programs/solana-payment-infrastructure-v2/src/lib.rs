use anchor_lang::prelude::*;

pub mod constants;
pub mod state;

use crate::state::*;

declare_id!("7yVfRkHj6sNn9Lp9M4YxK8qW2vE5uT1zS3rB6nC8mD9i");

#[program]
pub mod solana_payment_infrastructure_v2 {
    use super::*;

    pub fn initialize_merchant(_ctx: Context<InitializeMerchant>, _name: String) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeMerchant {}
