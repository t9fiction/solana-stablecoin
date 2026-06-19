use anchor_lang::prelude::*;
use crate::state::Config;
use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct TogglePause<'info> {
    #[account(
        mut,
        seeds = [b"config"],
        bump = config.bump,
        has_one = admin @ ErrorCode::UnauthorizedAdmin // Ensure caller is the admin
    )]
    pub config: Account<'info, Config>,
    
    pub admin: Signer<'info>,
}

pub fn toggle_pause(ctx: Context<TogglePause>, paused: bool) -> Result<()> {
    let config = &mut ctx.accounts.config;
    config.paused = paused;
    msg!("Minting paused status: {}", paused);
    Ok(())
}