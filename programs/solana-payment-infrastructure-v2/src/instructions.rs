use anchor_lang::prelude::*;
use crate::state::MerchantAccount;
use crate::constants::MERCHANT_SEED;

#[derive(Accounts)]
#[instruction(merchant_id: String)]
pub struct InitializeMerchant<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = 8 + MerchantAccount::SIZE,
        seeds = [MERCHANT_SEED, owner.key().as_ref(), merchant_id.as_bytes()],
        bump
    )]
    pub merchant: Account<'info, MerchantAccount>,

    pub system_program: Program<'info, System>,
}

pub fn handle_initialize_merchant(
    ctx: Context<InitializeMerchant>,
    merchant_id: String,
    fee_bps: u16,
) -> Result<()> {
    let merchant = &mut ctx.accounts.merchant;
    merchant.owner = ctx.accounts.owner.key();
    merchant.merchant_id = merchant_id;
    merchant.fee_bps = fee_bps;
    merchant.active = true;
    merchant.bump = ctx.bumps.merchant;

    msg!("Merchant account initialized for: {}", merchant.merchant_id);
    Ok(())
}