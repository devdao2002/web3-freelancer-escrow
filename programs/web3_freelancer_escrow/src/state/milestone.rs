use anchor_lang::prelude::*;
use super::enums::MilestoneStatus;

#[account]
pub struct Milestone {
    pub job: Pubkey,
    pub index: u8,
    pub amount: u64,
    pub deadline: i64,
    pub status: MilestoneStatus,
}

impl Milestone {
    pub const SIZE: usize = 32 + 1 + 8 + 8 + 1;
}