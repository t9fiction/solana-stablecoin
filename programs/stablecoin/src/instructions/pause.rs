use anchor_lang::prelude::*;
use crate::state::Config;
use crate::error::ErrorCode;


#[derive(Accounts)]
pub struct AdminAction<'info> {
    #[account(
        mut,
        seeds = [b"config"],
        bump = config.bump,
        has_one = admin @ ErrorCode::UnauthorizedAdmin
    )]
    pub config: Account<'info, Config>,
    pub admin: Signer<'info>,
}

pub fn pause_minting(ctx: Context<AdminAction>) -> Result<()> {
    let config = &mut ctx.accounts.config;
    config.paused = true;
    msg!("Minting paused");
    Ok(())
}

pub fn unpause_minting(ctx: Context<AdminAction>) -> Result<()> {
    let config = &mut ctx.accounts.config;
    config.paused = false;
    msg!("Minting unpaused");
    Ok(())
}