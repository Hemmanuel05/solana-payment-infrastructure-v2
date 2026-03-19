use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod events;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("Pay2W7X9vH2v5L8kR6Q8vX8H2v5L8kR6Q8vX8H2v5L8");

/// # Solana Payment Infrastructure V2
/// 
/// This program provides a robust framework for handling payments on the Solana blockchain.
/// It supports both SOL and SPL token transfers with integrated fee management and event logging.
/// 
/// The architecture is designed to be modular, separating instruction logic, state, and error handling.
#[program]
pub mod solana_payment_infrastructure_v2 {
    use super::*;

    /// Initializes the payment program configuration and global state.
    /// 
    /// Sets up the authority and the base platform configuration required for operations.
    /// 
    /// # Arguments
    /// * `ctx` - The program context containing the accounts.
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        instructions::initialize::handler(ctx)
    }

    /// Processes a payment from a customer to a merchant.
    /// 
    /// This function handles the transfer of funds and logs the transaction details via events.
    /// 
    /// # Arguments
    /// * `ctx` - The program context containing the accounts.
    /// * `amount` - The total amount to be transferred in lamports or token atoms.
    /// * `order_id` - A unique string identifier for the transaction, used for off-chain matching.
    pub fn process_payment(ctx: Context<ProcessPayment>, amount: u64, order_id: String) -> Result<()> {
        instructions::payment::handler(ctx, amount, order_id)
    }
}
