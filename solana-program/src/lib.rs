use anchor_lang::prelude::*;

pub mod state;
pub mod instructions;
pub mod errors;
pub mod coprocessor_syscall;

use instructions::*;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod fhe_swap {
    use super::*;

    pub fn lock_sol(
        ctx: Context<LockSol>,
        direction: u8,
        amount: u64,
        ct_swap_ok: [u8; 8192],
        xmr_addr: [u8; 95],
    ) -> Result<()> {
        instructions::lock_sol(ctx, direction, amount, ct_swap_ok, xmr_addr)
    }

    pub fn release(ctx: Context<Release>) -> Result<()> {
        instructions::release(ctx)
    }
}