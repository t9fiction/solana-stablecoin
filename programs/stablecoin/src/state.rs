use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin: Pubkey, // 32 bytes
    pub minter: Pubkey, // 32 bytes
    pub mint: Pubkey, // 32 bytes
    pub paused: bool,
    pub bump: u8,      // 1 byte
    pub mint_bump: u8, // 1 byte
}
