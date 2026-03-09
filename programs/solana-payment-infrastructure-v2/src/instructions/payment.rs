use anchor_lang::prelude::*;
use crate::state::*;
use crate::constants::*;

#[derive(Accounts)]
#[instruction(payment_id: String)]
pub struct ProcessPayment<'info> {
    #[account(mut)]
    pub customer: Signer<'info>,

    /// CHECK: This is the recipient of the funds
    #[account(mut)]
    pub merchant_owner: AccountInfo<'info>,

    #[account(
        mut,
        seeds = [SEED_MERCHANT, merchant_owner.key().as_ref()],
        bump = merchant.bump
    )]
    pub merchant: Account<'info, Merchant>,

    #[account(
        init,
        payer = customer,
        space = 8 + PaymentRecord::LEN,
        seeds = [SEED_PAYMENT, payment_id.as_bytes()],
        bump
    )]
    pub payment_record: Account<'info, PaymentRecord>,

    pub system_program: Program<'info, System>,
}

pub fn handle_process_payment(ctx: Context<ProcessPayment>, payment_id: String, amount: u64) -> Result<()> {
    // Perform the transfer
    let ix = anchor_lang::solana_program::system_instruction::transfer(
        &ctx.accounts.customer.key(),
        &ctx.accounts.merchant_owner.key(),
        amount,
    );
    
    anchor_lang::solana_program::program::invoke(
        &ix,
        &[
            ctx.accounts.customer.to_account_info(),
            ctx.accounts.merchant_owner.to_account_info(),
        ],
    )?;

    // Record payment state
    let payment_record = &mut ctx.accounts.payment_record;
    payment_record.customer = ctx.accounts.customer.key();
    payment_record.merchant = ctx.accounts.merchant.key();
    payment_record.amount = amount;
    payment_record.payment_id = payment_id;
    payment_record.timestamp = Clock::get()?.unix_timestamp;
    payment_record.status = PaymentStatus::Completed;

    // Update merchant stats
    ctx.accounts.merchant.total_payments += 1;

    msg!("Payment of {} lamports processed successfully", amount);
    Ok(())
}