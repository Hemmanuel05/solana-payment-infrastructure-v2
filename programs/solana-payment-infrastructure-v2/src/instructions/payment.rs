use anchor_lang::prelude::*;
use anchor_lang::solana_program::{program::invoke, system_instruction};
use crate::state::*;
use crate::errors::PaymentError;
use crate::events::PaymentProcessed;

#[derive(Accounts)]
#[instruction(amount: u64, reference_id: String)]
pub struct ProcessPayment<'info> {
    #[account(mut)]
    pub sender: Signer<'info>,

    /// CHECK: Recipient of the payment
    #[account(mut)]
    pub recipient: AccountInfo<'info>,

    #[account(
        seeds = [b"global-config"],
        bump = config.bump,
    )]
    pub config: Account<'info, GlobalConfig>,

    /// CHECK: Treasury account from config
    #[account(
        mut,
        address = config.treasury
    )]
    pub treasury: AccountInfo<'info>,

    #[account(
        init,
        payer = sender,
        space = 8 + 32 + 32 + 8 + 8 + 1 + 8 + (4 + reference_id.len()) + 1,
        seeds = [b"payment", reference_id.as_bytes()],
        bump
    )]
    pub payment_record: Account<'info, PaymentRecord>,

    pub system_program: Program<'info, System>,
}

pub fn process_payment(ctx: Context<ProcessPayment>, amount: u64, reference_id: String) -> Result<()> {
    let config = &ctx.accounts.config;
    
    require!(amount > 0, PaymentError::InvalidAmount);
    require!(
        reference_id.len() <= PaymentRecord::MAX_REFERENCE_LENGTH, 
        PaymentError::ReferenceTooLong
    );

    let fee = config.calculate_fee(amount);
    let net_amount = amount.checked_sub(fee).ok_or(PaymentError::Overflow)?;

    // Transfer fee to treasury
    if fee > 0 {
        invoke(
            &system_instruction::transfer(
                ctx.accounts.sender.key,
                ctx.accounts.treasury.key,
                fee,
            ),
            &[
                ctx.accounts.sender.to_account_info(),
                ctx.accounts.treasury.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
        )?;
    }

    // Transfer net amount to recipient
    invoke(
        &system_instruction::transfer(
            ctx.accounts.sender.key,
            ctx.accounts.recipient.key,
            net_amount,
        ),
        &[
            ctx.accounts.sender.to_account_info(),
            ctx.accounts.recipient.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;

    // Initialize record
    let record = &mut ctx.accounts.payment_record;
    record.sender = ctx.accounts.sender.key();
    record.recipient = ctx.accounts.recipient.key();
    record.amount = amount;
    record.fee = fee;
    record.status = PaymentStatus::Completed;
    record.timestamp = Clock::get()?.unix_timestamp;
    record.reference_id = reference_id.clone();
    record.bump = ctx.bumps.payment_record;

    emit!(PaymentProcessed {
        sender: record.sender,
        recipient: record.recipient,
        amount: record.amount,
        fee: record.fee,
        reference_id,
    });

    Ok(())
}
