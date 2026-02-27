use anchor_lang::prelude::*;

#[account]
pub struct Merchant {
    pub owner: Pubkey,
    pub business_name: String,
    pub bump: u8,
}

impl Merchant {
    pub const MAX_SIZE: usize = 8 + 32 + (4 + 32) + 1;
}

#[account]
pub struct Payment {
    pub merchant: Pubkey,
    pub customer: Pubkey,
    pub amount: u64,
    pub order_id: String,
    pub status: PaymentStatus,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq, InitSpace)]
pub enum PaymentStatus {
    Pending,
    Completed,
    Refunded,
}

impl Payment {
    pub const MAX_SIZE: usize = 8 + 32 + 32 + 8 + (4 + 32) + 1 + 1;
}