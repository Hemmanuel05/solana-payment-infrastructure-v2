use anchor_lang::prelude::*;

declare_id!("Pay2V2111111111111111111111111111111111111");

#[program]
pub mod solana_payment_infrastructure_v2 {
    use super::*;

    /// Initializes the payment configuration for the protocol
    pub fn initialize_payment_config(ctx: Context<InitializePaymentConfig>, fee_bps: u16) -> Result<()> {
        require!(fee_bps <= 10000, PaymentError::InvalidFee);
        let config = &mut ctx.accounts.payment_config;
        config.authority = ctx.accounts.authority.key();
        config.fee_bps = fee_bps;
        msg!("Payment configuration initialized with fee: {} bps", fee_bps);
        Ok(())
    }

    /// Processes a payment through the protocol
    pub fn process_payment(ctx: Context<ProcessPayment>, amount: u64) -> Result<()> {
        require!(amount > 0, PaymentError::AmountTooSmall);
        // In a real scenario, SPL token transfer logic or native SOL transfer logic would be here
        msg!("Processing payment of {} lamports to {}", amount, ctx.accounts.recipient.key());
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializePaymentConfig<'info> {
    #[account(init, payer = authority, space = 8 + 32 + 2)]
    pub payment_config: Account<'info, PaymentConfig>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ProcessPayment<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    /// CHECK: Recipient of the funds
    #[account(mut)]
    pub recipient: AccountInfo<'info>,
    pub payment_config: Account<'info, PaymentConfig>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct PaymentConfig {
    pub authority: Pubkey,
    pub fee_bps: u16,
}

#[error_code]
pub enum PaymentError {
    #[msg("Fee basis points cannot exceed 10000")]
    InvalidFee,
    #[msg("Payment amount must be greater than zero")]
    AmountTooSmall,
}