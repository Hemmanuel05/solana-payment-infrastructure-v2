use anchor_lang::prelude::*;
use anchor_lang::solana_program::{program::invoke, system_instruction};
use crate::state::*;
use crate::errors::PaymentError;
use crate::events::PaymentProcessed;

#[derive(Accounts)]
pub struct ProcessPayment<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    /// CHECK: Merchant receiver account
    #[account(mut)]
    pub merchant_receiver: AccountInfo<'info>,
    #[account(
        seeds = [b"merchant", merchant_receiver.key().as_ref()],
        bump = merchant_state.bump
    )]
    pub merchant_state: Account<'info, MerchantState>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

/// Processes the transfer of SOL and emits an event for downstream indexing
pub fn handler(ctx: Context<ProcessPayment>, amount: u64, reference_id: u64) -> Result<()> {
    require!(amount > 0, PaymentError::InvalidAmount);

    let ix = system_instruction::transfer(
        &ctx.accounts.payer.key(),
        &ctx.accounts.merchant_receiver.key(),
        amount,
    );

    invoke(
        &ix,
        &[
            ctx.accounts.payer.to_account_info(),
            ctx.accounts.merchant_receiver.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;

    emit!(PaymentProcessed {
        payer: ctx.accounts.payer.key(),
        merchant: ctx.accounts.merchant_receiver.key(),
        amount,
        timestamp: Clock::get()?.unix_timestamp,
        reference_id,
    });

    Ok(())
}