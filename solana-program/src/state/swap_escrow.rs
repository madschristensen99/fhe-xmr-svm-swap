use anchor_lang::prelude::*;

#[account]
pub struct SwapEscrow {
    pub direction: u8,      // 0 = SOL→XMR, 1 = XMR→SOL
    pub user: Pubkey,
    pub amount: u64,
    pub ct_swap_ok: [u8; 8192],
    pub xmr_addr: [u8; 95],
    pub status: u8,         // Locked = 0, Released = 1
}

impl SwapEscrow {
    pub const LEN: usize = 1  // direction
        + 32 // user
        + 8  // amount
        + 8192 // ct_swap_ok
        + 95 // xmr_addr
        + 1; // status
}