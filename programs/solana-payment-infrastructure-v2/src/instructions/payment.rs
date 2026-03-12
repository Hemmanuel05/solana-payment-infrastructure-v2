use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::PaymentError;

pub fn process_payment(ctx: Context<ProcessPayment>, amount: u64, order_id: [u8; 32]) -> Result<()> {
    let config = &ctx.accounts.config;
    
    require!(!config.paused, PaymentError::ContractPaused);

    let fee = (amount as u128)
        .checked_mul(config.fee_bps as u128)
        .ok_or(PaymentError::ArithmeticOverflow)?
        .checked_div(10000)
        .ok_or(PaymentError::ArithmeticOverflow)? as u64;

    let merchant_amount = amount.checked_sub(fee).ok_or(PaymentError::ArithmeticOverflow)?;

    // Transfer fee to treasury
    anchor_lang::solana_program::program::invoke(
        &anchor_lang::solana_program::system_instruction::transfer(
            &ctx.accounts.customer.key(),
            &config.treasury,
            fee,
        ),
        &[
            ctx.accounts.customer.to_account_info(),
            ctx.accounts.treasury.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;

    // Transfer amount to merchant
    anchor_lang::solana_program::program::invoke(
        &anchor_lang::solana_program::system_instruction::transfer(
            &ctx.accounts.customer.key(),
            &ctx.accounts.merchant.key(),
            merchant_amount,
        ),
        &[
            ctx.accounts.customer.to_account_info(),
            ctx.accounts.merchant.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;

    // Record payment details
    let record = &mut ctx.accounts.payment_record;
    record.merchant = ctx.accounts.merchant.key();
    record.customer = ctx.accounts.customer.key();
    record.amount = amount;
    record.timestamp = Clock::get()?.unix_timestamp;
    record.order_id = order_id;
    record.status = PaymentStatus::Completed;
    record.bump = *ctx.bumps.get("payment_record").unwrap();

    Ok(())
}

#[derive(Accounts)]
#[instruction(amount: u64, order_id: [u8; 32])]
pub struct ProcessPayment<'info> {
    #[account(mut)]
    pub customer: Signer<'info>,

    /// CHECK: Recipient of the payment
    #[account(mut)]
    pub merchant: AccountInfo<'info>,

    #[account(
        seeds = [b"global_config"],
        bump = config.bump
    )]
    pub config: Account<'info, GlobalConfig>,

    /// CHECK: Validated via equality check with config.treasury
    #[account(mut, address = config.treasury)]
    pub treasury: AccountInfo<'info>,

    #[account(
        init,
        payer = customer,
        space = PaymentRecord::SIZE,
        seeds = [b"payment", order_id.as_ref()],
        bump
    )]
    pub payment_record: Account<'info, PaymentRecord>,

    pub system_program: Program<'info, System>,
}
