use anchor_lang::prelude::*;
use crate::state::*;
use crate::constants::*;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + GlobalConfig::INIT_SPACE,
        seeds = [GLOBAL_CONFIG_SEED],
        bump
    )]
    pub config: Account<'info, GlobalConfig>,

    #[account(mut)]
    pub admin: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(name: String)]
pub struct CreateMerchant<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + MerchantAccount::INIT_SPACE,
        seeds = [MERCHANT_SEED, owner.key().as_ref()],
        bump
    )]
    pub merchant_account: Account<'info, MerchantAccount>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handle_initialize(ctx: Context<Initialize>, admin_fee: u16) -> Result<()> {
    let config = &mut ctx.accounts.config;
    config.admin = ctx.accounts.admin.key();
    config.admin_fee = admin_fee;
    config.is_paused = false;
    config.bump = ctx.bumps.config;
    Ok(())
}

pub fn handle_create_merchant(ctx: Context<CreateMerchant>, name: String) -> Result<()> {
    let merchant = &mut ctx.accounts.merchant_account;
    merchant.owner = ctx.accounts.owner.key();
    merchant.name = name;
    merchant.total_volume = 0;
    merchant.order_count = 0;
    merchant.bump = ctx.bumps.merchant_account;
    Ok(())
}