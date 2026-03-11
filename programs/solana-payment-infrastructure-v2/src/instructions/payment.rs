use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::PaymentError;

#[derive(Accounts)]
#[instruction(amount: u64, order_id: String)]
pub struct ProcessPayment<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        seeds = [b"merchant", merchant_config.owner.as_ref()],
        bump = merchant_config.bump,
    )]
    pub merchant_config: Account<'info, MerchantConfig>,

    #[account(
        init,
        payer = payer,
        space = 8 + 32 + 8 + 4 + 32 + 8 + 1, // Discrim + Merchant + Amount + OrderId(len+content) + Timestamp + Status
        seeds = [b"payment", merchant_config.key().as_ref(), order_id.as_bytes()],
        bump
    )]
    pub payment_record: Account<'info, PaymentRecord>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<ProcessPayment>, amount: u64, order_id: String) -> Result<()> {
    let merchant_config = &ctx.accounts.merchant_config;
    let payment_record = &mut ctx.accounts.payment_record;

    // Business logic validation
    require!(amount > 0, PaymentError::AmountTooLow);
    require!(order_id.len() <= 32, PaymentError::OrderIdTooLong);

    // Calculate fee (bps: 10000 = 100%)
    let fee = (amount as u128)
        .checked_mul(merchant_config.fee_percentage as u128)
        .and_then(|v| v.checked_div(10000))
        .ok_or(PaymentError::MathOverflow)? as u64;

    // Update payment record
    payment_record.merchant = merchant_config.key();
    payment_record.amount = amount;
    payment_record.order_id = order_id;
    payment_record.timestamp = Clock::get()?.unix_timestamp;
    payment_record.status = 1; // 1 = Completed

    msg!("Payment processed: {} for merchant {}. Fee: {}", amount, payment_record.merchant, fee);

    Ok(())
}