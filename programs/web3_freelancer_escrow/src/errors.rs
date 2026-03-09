use anchor_lang::prelude::*;

#[error_code]
pub enum EscrowError {
    #[msg("Invalid milestone status")]
    InvalidStatus,
    #[msg("Deadline not reached")]
    DeadlineNotReached,
}