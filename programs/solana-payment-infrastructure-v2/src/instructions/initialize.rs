use anchor_lang::prelude::*;
use crate::state::*;
use crate::constants::*;

#[derive(Accounts)]
#[instruction(name: String)]
pub struct InitializeMerchant<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = 8 + Merchant::LEN,
        seeds = [SEED_MERCHANT, owner.key().as_ref()],
        bump
    )]
    pub merchant: Account<'info, Merchant>,

    pub system_program: Program<'info, System>,
}

pub fn handle_initialize_merchant(ctx: Context<InitializeMerchant>, name: String) -> Result<()> {
    let merchant = &mut ctx.accounts.merchant;
    merchant.owner = ctx.accounts.owner.key();
    merchant.name = name;
    merchant.total_payments = 0;
    merchant.is_active = true;
    merchant.bump = ctx.bumps.merchant;
    
    msg!("Merchant account initialized for: {}", merchant.name);
    Ok(())
}