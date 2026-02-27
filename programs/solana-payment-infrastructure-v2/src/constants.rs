use anchor_lang::prelude::*;

#[constant]
pub const MERCHANT_SEED: &[u8] = b"merchant";

#[constant]
pub const PAYMENT_SEED: &[u8] = b"payment";

pub const MAX_NAME_LENGTH: usize = 32;
pub const MAX_ORDER_ID_LENGTH: usize = 32;