use anchor_lang::prelude::*;
use anchor_spl::token_interface::{mint_to, Mint, MintTo, TokenAccount, TokenInterface};
use crate::state::Config;

#[derive(Accounts)]
pub struct MintTokens<'info> {
    #[account(seeds = [b"config"], bump = config.bump)]
    // pub config: Account<'info, Config>,
    pub config: Box<Account<'info, Config>>,
    
    #[account(mut, address = config.mint)] //Token to be created
    pub mint: InterfaceAccount<'info, Mint>,
    
    #[account(mut)] //Account to receive the tokens
    pub destination: InterfaceAccount<'info, TokenAccount>,
    
    #[account(mut, address = config.minter)] //only specified account can mint new tokens
    pub minter: Signer<'info>,

    pub token_program: Interface<'info, TokenInterface>,
}

pub fn mint_tokens(ctx: Context<MintTokens>, amount: u64) -> Result<()> {

    // Check if the contract is paused
    require!(!ctx.accounts.config.paused, crate::error::ErrorCode::MintPaused);

    let config = &ctx.accounts.config;
    let signer_seeds: &[&[&[u8]]] = &[&[b"config", &[config.bump]]];

    /*
     * This is a Cross-Program Invocation (CPI).
     * You are "calling" the Token-2022 program to tell it:
     * "Please mint amount tokens from the mint vault and
     * send them to the destination account."
     */
    mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            MintTo {
                mint: ctx.accounts.mint.to_account_info(),
                to: ctx.accounts.destination.to_account_info(),
                authority: ctx.accounts.config.to_account_info(),
            },
            signer_seeds,
        ),
        amount,
    )?;
    
    msg!("Minted {} tokens", amount);
    Ok(())
}