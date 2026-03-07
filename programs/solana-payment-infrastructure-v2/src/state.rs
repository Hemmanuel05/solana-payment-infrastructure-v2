use anchor_lang::prelude::*;

#[account]
pub struct Merchant {
    pub owner: Pubkey,
    pub merchant_id: String, // Max 32 chars
    pub name: String,        // Max 64 chars
    pub bump: u8,
}

impl Merchant {
    pub const MAX_SIZE: usize = 32 + (4 + 32) + (4 + 64) + 1;
}

#[account]
pub struct PaymentConfig {
    pub admin: Pubkey,
    pub fee_bps: u16,
    pub fee_recipient: Pubkey,
    pub is_paused: bool,
    pub bump: u8,
}

impl PaymentConfig {
    pub const MAX_SIZE: usize = 32 + 2 + 32 + 1 + 1;
}