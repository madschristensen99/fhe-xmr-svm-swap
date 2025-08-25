use anchor_lang::prelude::*;

extern "C" {
    pub fn verify_ciphertext(ct_ptr: *const u8, ct_len: u32) -> u64;
    pub fn decrypt_share(ct_ptr: *const u8, ct_len: u32, out_key: *mut u8) -> u64;
}

pub fn verify_fhe_ciphertext(ciphertext: &[u8]) -> Result<bool> {
    require!(ciphertext.len() == 8192, ErrorCode::InvalidCiphertextLength);
    
    let result = unsafe { verify_ciphertext(ciphertext.as_ptr(), ciphertext.len() as u32) };
    
    match result {
        0 => Ok(true),
        1 => Ok(false),
        _ => Err(ErrorCode::CiphertextVerificationFailed.into()),
    }
}

pub fn decrypt_fhe_share(ciphertext: &[u8]) -> Result<[u8; 32]> {
    require!(ciphertext.len() == 8192, ErrorCode::InvalidCiphertextLength);
    
    let mut key = [0u8; 32];
    let result = unsafe { decrypt_share(ciphertext.as_ptr(), ciphertext.len() as u32, key.as_mut_ptr()) };
    
    match result {
        0 => Ok(key),
        _ => Err(ErrorCode::DecryptionFailed.into()),
    }
}

#[error_code]
pub enum ErrorCode {
    #[msg("Invalid ciphertext length")]
    InvalidCiphertextLength,
    #[msg("Ciphertext verification failed")]
    CiphertextVerificationFailed,
    #[msg("Decryption failed")]
    DecryptionFailed,
}