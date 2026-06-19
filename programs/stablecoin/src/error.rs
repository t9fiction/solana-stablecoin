use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Custom error message")]
    CustomError,
    
    #[msg("Minting is currently paused by the admin")]
    MintPaused,
    
    #[msg("You are not authorized to perform this action")]
    UnauthorizedAdmin,
}