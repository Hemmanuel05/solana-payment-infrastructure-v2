use anchor_lang::prelude::*;

#[account]
pub struct GlobalConfig {
    pub admin: Pubkey,
    pub treasury: Pubkey,
    pub fee_bps: u16,
    pub paused: bool,
    pub bump: u8,
}

impl GlobalConfig {
    pub const SIZE: usize = 8 + 32 + 32 + 2 + 1 + 1;
}

#[account]
pub struct PaymentRecord {
    pub merchant: Pubkey,
    pub customer: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
    pub order_id: [u8; 32],
    pub status: PaymentStatus,
    pub bump: u8,
}

impl PaymentRecord {
    pub const SIZE: usize = 8 + 32 + 32 + 8 + 8 + 32 + 1 + 1;
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum PaymentStatus {
    Pending,
    Completed,
    Refunded,
    Cancelled,
}
