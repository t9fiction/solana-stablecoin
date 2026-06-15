use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin: Pubkey, // 32 bytes
    pub bump: u8,      // 1 byte
}
