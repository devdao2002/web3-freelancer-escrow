use anchor_lang::prelude::*;

#[account]
pub struct Job {
    pub employer: Pubkey,
    pub freelancer: Pubkey,
    pub job_id: u64,
    pub total_milestones: u8,
}

impl Job {
    pub const SIZE: usize = 32 + 32 + 8 + 1;
}