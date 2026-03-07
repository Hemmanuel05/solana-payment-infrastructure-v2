use anchor_lang::prelude::*;
use crate::state::*;

#[derive(Accounts)]
#[instruction(merchant_id: String)]
pub struct InitializeMerchant<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = 8 + Merchant::MAX_SIZE,
        seeds = [b"merchant", owner.key().as_ref(), merchant_id.as_bytes()],
        bump
    )]
    pub merchant: Account<'info, Merchant>,

    pub system_program: Program<'info, System>,
}

pub fn initialize_merchant(
    ctx: Context<InitializeMerchant>,
    merchant_id: String,
    name: String,
) -> Result<()> {
    let merchant = &mut ctx.accounts.merchant;
    merchant.owner = ctx.accounts.owner.key();
    merchant.merchant_id = merchant_id;
    merchant.name = name;
    merchant.bump = *ctx.bumps.get("merchant").unwrap();
    Ok(())
}