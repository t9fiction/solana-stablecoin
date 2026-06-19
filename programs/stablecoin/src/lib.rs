pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;
use crate::instructions::*;
// pub use constants::*;
// pub use instructions::*;
// pub use state::*;

declare_id!("DxVPwvQff5mhTUxhiV72ZwCs9YMd14hZLbU3a3G9bh5N");

#[program]
pub mod stablecoin {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, minter: Pubkey) -> Result<()> {
        initialize::handler(ctx, minter)
    }

    pub fn mint_tokens(ctx: Context<MintTokens>, amount: u64) -> Result<()> {
        instructions::mint_tokens(ctx, amount)
    }

    pub fn pause_minting(ctx: Context<AdminAction>) -> Result<()> {
        instructions::pause::pause_minting(ctx)
    }

    pub fn unpause_minting(ctx: Context<AdminAction>) -> Result<()> {
        instructions::pause::unpause_minting(ctx)
    }

    pub fn burn_tokens(ctx: Context<BurnTokens>, amount: u64) -> Result<()> {
    instructions::burn::burn_tokens(ctx, amount)
}
}
