use anchor_lang::prelude::*;
use crate::state::*;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::Mint;
// use crate::state::Config;


#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = 8 + Config::INIT_SPACE,
        seeds = [b"config"],
        bump
    )]
    pub config: Account<'info, Config>,

    #[account(
        init,
        payer = admin,
        mint::decimals = 6,
        mint::authority = config,
        mint::freeze_authority = config,
        seeds = [b"mint"],
        bump
    )]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Initialize>, minter: Pubkey) -> Result<()> {
    let config = &mut ctx.accounts.config;
    config.admin = ctx.accounts.admin.key(); // Save the signer as admin
    config.minter = minter;
    config.mint = ctx.accounts.mint.key();
    config.paused = false;
    config.bump = ctx.bumps.config;
    config.mint_bump = ctx.bumps.mint;
    msg!("Config account created with admin: {}", config.admin);
    Ok(())
}
