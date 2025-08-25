use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, TokenAccount, Transfer, Token as TokenProgram};
use anchor_spl::associated_token::AssociatedToken;

use crate::errors::FheSwapError;
use crate::state::swap_escrow::SwapEscrow;
use crate::coprocessor_syscall::verify_fhe_ciphertext;


#[derive(Accounts)]
#[instruction(direction: u8, amount: u64, ct_swap_ok: [u8; 8192], xmr_addr: [u8; 95])]
pub struct LockSol<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    
    #[account(
        init,
        payer = user,
        space = SwapEscrow::LEN + 8,
        seeds = [b"swap_escrow", user.key().as_ref()],
        bump
    )]
    pub swap_escrow: Account<'info, SwapEscrow>,
    
    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,
    
    #[account(
        init,
        payer = user,
        associated_token::mint = token_mint,
        associated_token::authority = swap_escrow
    )]
    pub escrow_token_account: Account<'info, TokenAccount>,
    
    pub token_mint: Account<'info, Mint>,
    pub token_program: Program<'info, TokenProgram>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn lock_sol_handler(
    ctx: Context<LockSol>,
    direction: u8,
    amount: u64,
    ct_swap_ok: [u8; 8192],
    xmr_addr: [u8; 95],
) -> Result<()> {
    require!(direction <= 1, FheSwapError::InvalidDirection);
    require!(amount > 0, FheSwapError::InvalidAmount);
    require!(xmr_addr.iter().any(|&b| b != 0), FheSwapError::InvalidXmrAddress);
    
    verify_fhe_ciphertext(&ct_swap_ok)?;
    
    let swap_escrow = &mut ctx.accounts.swap_escrow;
    swap_escrow.direction = direction;
    swap_escrow.user = ctx.accounts.user.key();
    swap_escrow.amount = amount;
    swap_escrow.ct_swap_ok = ct_swap_ok;
    swap_escrow.xmr_addr = xmr_addr;
    swap_escrow.status = 0; // Locked
    
    let cpi_accounts = Transfer {
        from: ctx.accounts.user_token_account.to_account_info(),
        to: ctx.accounts.escrow_token_account.to_account_info(),
        authority: ctx.accounts.user.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
    
    token::transfer(cpi_ctx, amount)?;
    
    Ok(())
}