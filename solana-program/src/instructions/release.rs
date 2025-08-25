use anchor_lang::prelude::*;
use anchor_spl::token::{self, TokenAccount, Transfer, Token as TokenProgram};

use crate::errors::FheSwapError;
use crate::state::swap_escrow::SwapEscrow;


#[derive(Accounts)]
pub struct Release<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    
    #[account(
        mut,
        seeds = [b"swap_escrow", user.key().as_ref()],
        bump,
        constraint = swap_escrow.status == 0 @ FheSwapError::SwapAlreadyCompleted
    )]
    pub swap_escrow: Account<'info, SwapEscrow>,
    
    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = swap_escrow
    )]
    pub escrow_token_account: Account<'info, TokenAccount>,
    
    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,
    
    pub token_mint: Account<'info, Mint>,
    pub token_program: Program<'info, TokenProgram>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

pub fn release_handler(ctx: Context<Release>) -> Result<()> {
    let swap_amount = ctx.accounts.swap_escrow.amount;
    
    ctx.accounts.swap_escrow.status = 1; // Released
    
    let cpi_accounts = Transfer {
        from: ctx.accounts.escrow_token_account.to_account_info(),
        to: ctx.accounts.user_token_account.to_account_info(),
        authority: ctx.accounts.swap_escrow.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let user_key = ctx.accounts.swap_escrow.user;
    let seeds = &[b"swap_escrow", user_key.as_ref(), &[ctx.bumps.swap_escrow]];
    let seed_slices: &[&[&[u8]]] = &[&*seeds];
    let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, seed_slices);
    
    token::transfer(cpi_ctx, swap_amount)?;
    
    Ok(())
}