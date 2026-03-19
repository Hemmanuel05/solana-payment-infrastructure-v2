use anchor_lang::prelude::*;

#[account]
pub struct GlobalConfig {
    pub admin: Pubkey,
    pub treasury: Pubkey,
    pub fee_bps: u16,
    pub bump: u8,
}

impl GlobalConfig {
    pub const MAX_FEE_BPS: u16 = 1000; // 10%

    pub fn calculate_fee(&self, amount: u64) -> u64 {
        (amount as u128)
            .checked_mul(self.fee_bps as u128)
            .unwrap()
            .checked_div(10000)
            .unwrap() as u64
    }
}

#[account]
pub struct PaymentRecord {
    pub sender: Pubkey,
    pub recipient: Pubkey,
    pub amount: u64,
    pub fee: u64,
    pub status: PaymentStatus,
    pub timestamp: i64,
    pub reference_id: String,
    pub bump: u8,
}

impl PaymentRecord {
    pub const MAX_REFERENCE_LENGTH: usize = 32;

    pub fn is_active(&self) -> bool {
        self.status == PaymentStatus::Pending
    }
}

#[derive(AnchorSerialize, AnchorDeserialize, Copy, Clone, PartialEq, Eq)]
pub enum PaymentStatus {
    Pending,
    Completed,
    Refunded,
}
